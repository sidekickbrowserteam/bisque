//! The UI Automation client: finds the fixture window and checks it the way a screen reader
//! reads it.

// The Windows API's constant names (`UIA_ButtonControlTypeId`) are used as patterns.
#![allow(non_upper_case_globals)]

use std::cell::Cell;
use std::ops::Deref;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::core::{BSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::StationsAndDesktops::{GetProcessWindowStation, GetThreadDesktop, GetUserObjectInformationW, UOI_NAME};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowThreadProcessId, SetForegroundWindow, ShowWindow, SM_CXSCREEN, SM_CYSCREEN, SW_MINIMIZE,
    SW_RESTORE,
};

use bisque_ui::core::SelectionConfig;
use bisque_ui::{Collection, Item};

use crate::run::{poll, poll_while, wide, Page, R};
use crate::{Log, Shared, WIDE};

pub const API: &str = "UI Automation";

fn e(err: windows::core::Error) -> String {
    format!("{err}")
}

struct Client {
    uia: IUIAutomation,
    window: IUIAutomationElement,
    hwnd: HWND,
    /// How often the probe may still bring its window to the front.
    raises: Cell<u8>,
    page: Page,
}

impl Deref for Client {
    type Target = Page;

    fn deref(&self) -> &Page {
        &self.page
    }
}

impl Client {
    fn cond(&self, prop: UIA_PROPERTY_ID, value: VARIANT) -> R<IUIAutomationCondition> {
        unsafe { self.uia.CreatePropertyCondition(prop, &value).map_err(e) }
    }

    /// All descendants of the window matching `prop == value`.
    fn all(&self, prop: UIA_PROPERTY_ID, value: VARIANT) -> R<Vec<IUIAutomationElement>> {
        let c = self.cond(prop, value)?;
        unsafe {
            let arr = self.window.FindAll(TreeScope_Descendants, &c).map_err(e)?;
            let n = arr.Length().map_err(e)?;
            (0..n).map(|i| arr.GetElement(i).map_err(e)).collect()
        }
    }

    /// The first element named `name` with control type `ct`, waiting for it to appear.
    fn find(&self, name: &str, ct: UIA_CONTROLTYPE_ID) -> R<IUIAutomationElement> {
        poll(&self.ctx, || self.find_now(name, ct).ok_or_else(|| format!("no {} named {name:?}", control_type_name(ct))))
    }

    fn gone(&self, name: &str, ct: UIA_CONTROLTYPE_ID) -> R<()> {
        poll(&self.ctx, || match self.find_now(name, ct) {
            Some(_) => Err(format!("{name:?} is still there")),
            None => Ok(()),
        })
    }

    /// Only the app's own content: the title bar has a Button named "Close" too, and invoking that
    /// one closes the probe.
    fn find_now(&self, name: &str, ct: UIA_CONTROLTYPE_ID) -> Option<IUIAutomationElement> {
        let named = self.all(UIA_NamePropertyId, VARIANT::from(BSTR::from(name))).ok()?;
        named.into_iter().find(|el| unsafe { el.CurrentControlType() }.is_ok_and(|t| t == ct) && !self.in_title_bar(el))
    }

    fn in_title_bar(&self, el: &IUIAutomationElement) -> bool {
        unsafe { self.uia.RawViewWalker().and_then(|w| w.GetParentElement(el)).and_then(|p| p.CurrentControlType()) }
            .is_ok_and(|t| t == UIA_TitleBarControlTypeId)
    }

    fn focused_name(&self) -> R<String> {
        unsafe { self.uia.GetFocusedElement().and_then(|f| f.CurrentName()).map(|n| n.to_string()).map_err(e) }
    }

    /// Wait for the focus to be on `name`. That can only be seen while the window is in front: otherwise it is noted in
    /// `unseen` and the check goes on.
    fn wait_focus(&self, name: &str) -> R<()> {
        let compare = || {
            let f = self.focused_name()?;
            if f == name {
                Ok(())
            } else {
                Err(format!("focus is on {f:?}, expected {name:?}"))
            }
        };
        while self.in_front() || self.bring_to_front() {
            let r = poll_while(&self.ctx, Duration::from_secs(5), || self.in_front(), compare);
            if r.is_ok() || self.in_front() {
                return r;
            }
        }
        self.unseen.borrow_mut().push(format!("on {name:?}"));
        Ok(())
    }

    /// Whether the keyboard focus is in the probe's window, as Windows says and as the app was told.
    fn in_front(&self) -> bool {
        let front = unsafe { GetForegroundWindow() };
        front == self.hwnd && self.ctx.input(|i| i.focused)
    }

    fn wait_front(&self, limit: Duration) -> bool {
        poll_while(&self.ctx, limit, || true, || if self.in_front() { Ok(()) } else { Err(String::new()) }).is_ok()
    }

    /// Only with `--take-focus`, and not for ever.
    fn bring_to_front(&self) -> bool {
        let Some(left) = self.raises.get().checked_sub(1) else { return false };
        self.raises.set(left);
        unsafe {
            let _ = SetForegroundWindow(self.hwnd);
            if self.wait_front(Duration::from_secs(1)) {
                return true;
            }
            // Windows refuses that to a program the user isn't working with. A window that is restored is activated.
            let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.wait_front(Duration::from_secs(2))
    }

    fn invoke(&self, name: &str) -> R<()> {
        activate(&self.find(name, UIA_ButtonControlTypeId)?)
    }
}

/// The window in front, by its class and program. Not its title, which is the user's business.
fn who_is_in_front() -> String {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return "no window at all".into();
        }
        let mut class = [0; 256];
        let n = GetClassNameW(hwnd, &mut class);
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut path = [0; 1024];
        let mut len = path.len() as u32;
        let read = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).and_then(|process| {
            let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len);
            let _ = CloseHandle(process);
            read
        });
        let path = if read.is_ok() { String::from_utf16_lossy(&path[..len as usize]) } else { String::new() };
        let program = path.rsplit('\\').next().filter(|p| !p.is_empty()).unwrap_or("an unknown program");
        format!("a window of {program} (class {:?})", String::from_utf16_lossy(&class[..n.max(0) as usize]))
    }
}

/// Where the probe runs. Windows can only be in front in the window station `WinSta0`.
fn session() -> String {
    unsafe {
        let name = |object: HANDLE| {
            let mut buf = [0_u16; 128];
            let read = GetUserObjectInformationW(object, UOI_NAME, Some(buf.as_mut_ptr().cast()), size_of_val(&buf) as u32, None);
            let len = buf.iter().position(|c| *c == 0).unwrap_or(0);
            if read.is_ok() {
                String::from_utf16_lossy(&buf[..len])
            } else {
                "?".into()
            }
        };
        let station = GetProcessWindowStation().map_or("?".into(), |s| name(HANDLE(s.0)));
        let desktop = GetThreadDesktop(GetCurrentThreadId()).map_or("?".into(), |d| name(HANDLE(d.0)));
        let mut id = 0;
        let id = if ProcessIdToSessionId(GetCurrentProcessId(), &mut id).is_ok() { id.to_string() } else { "?".into() };
        format!("session {id}, {station}\\{desktop}, screen {} x {}", GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
    }
}

/// Activate it as a screen reader does: Invoke, or Expand for something that expands (AccessKit
/// offers no Invoke there, as UIA asks: a control has one or the other).
fn activate(el: &IUIAutomationElement) -> R<()> {
    unsafe {
        if let Ok(p) = el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) {
            return p.Invoke().map_err(e);
        }
        el.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).and_then(|p| p.Expand()).map_err(e)
    }
}

fn string_prop(el: &IUIAutomationElement, prop: UIA_PROPERTY_ID) -> String {
    unsafe { el.GetCurrentPropertyValue(prop).ok().and_then(|v| BSTR::try_from(&v).ok()).map(|b| b.to_string()).unwrap_or_default() }
}

fn int_prop(el: &IUIAutomationElement, prop: UIA_PROPERTY_ID) -> Option<i32> {
    unsafe { el.GetCurrentPropertyValue(prop).ok().and_then(|v| i32::try_from(&v).ok()) }
}

fn bool_prop(el: &IUIAutomationElement, prop: UIA_PROPERTY_ID) -> Option<bool> {
    unsafe { el.GetCurrentPropertyValue(prop).ok().and_then(|v| bool::try_from(&v).ok()) }
}

fn control_type_name(ct: UIA_CONTROLTYPE_ID) -> &'static str {
    match ct {
        UIA_ButtonControlTypeId => "Button",
        UIA_CheckBoxControlTypeId => "CheckBox",
        UIA_ComboBoxControlTypeId => "ComboBox",
        UIA_EditControlTypeId => "Edit",
        UIA_ListControlTypeId => "List",
        UIA_ListItemControlTypeId => "ListItem",
        UIA_WindowControlTypeId => "Window",
        UIA_RadioButtonControlTypeId => "RadioButton",
        UIA_GroupControlTypeId => "Group",
        UIA_HyperlinkControlTypeId => "Hyperlink",
        UIA_TabControlTypeId => "Tab",
        UIA_TabItemControlTypeId => "TabItem",
        UIA_ToolBarControlTypeId => "ToolBar",
        UIA_SeparatorControlTypeId => "Separator",
        UIA_SliderControlTypeId => "Slider",
        UIA_SpinnerControlTypeId => "Spinner",
        UIA_ProgressBarControlTypeId => "ProgressBar",
        UIA_MenuControlTypeId => "Menu",
        UIA_MenuBarControlTypeId => "MenuBar",
        UIA_MenuItemControlTypeId => "MenuItem",
        UIA_TreeControlTypeId => "Tree",
        UIA_TreeItemControlTypeId => "TreeItem",
        UIA_DataGridControlTypeId => "DataGrid",
        UIA_DataItemControlTypeId => "DataItem",
        _ => "element",
    }
}

fn connect(ctx: &egui::Context, title: &str) -> R<(IUIAutomation, IUIAutomationElement, HWND)> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().map_err(e)?;
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(e)?;
        let root = uia.GetRootElement().map_err(e)?;
        let pid = VARIANT::from(GetCurrentProcessId() as i32);
        let by_pid = uia.CreatePropertyCondition(UIA_ProcessIdPropertyId, &pid).map_err(e)?;
        let by_name = uia.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from(BSTR::from(title))).map_err(e)?;
        let both = uia.CreateAndCondition(&by_pid, &by_name).map_err(e)?;
        let start = Instant::now();
        let window = loop {
            if let Ok(w) = root.FindFirst(TreeScope_Children, &both) {
                break w;
            }
            if start.elapsed() > Duration::from_secs(60) {
                return Err("the probe window never appeared to UI Automation".into());
            }
            ctx.request_repaint();
            std::thread::sleep(Duration::from_millis(100));
        };
        let hwnd = window.CurrentNativeWindowHandle().map_err(e)?;
        Ok((uia, window, hwnd))
    }
}

/// Every check, each into `log` as soon as it is made.
pub fn run(ctx: &egui::Context, shared: &Arc<Mutex<Shared>>, log: &Log, title: &str, take_focus: bool) {
    log.about(session());
    let page = Page::new(ctx, shared, log);
    let (uia, window, hwnd) = match connect(ctx, title) {
        Ok(found) => found,
        Err(err) => {
            log.about(format!("in front: {}", who_is_in_front()));
            return page.connected(API, Err(err));
        }
    };
    page.connected(API, Ok("found by process id and title".into()));
    let c = Client { uia, window, hwnd, raises: Cell::new(if take_focus { 5 } else { 0 }), page };
    let front = c.wait_front(Duration::from_secs(3)) || c.bring_to_front();
    log.about(if front {
        "the window is in front".into()
    } else {
        format!("THE WINDOW ISN'T IN FRONT, so nothing about the focus can be checked. In front: {}", who_is_in_front())
    });
    let front_now = || if c.in_front() { "this window again".into() } else { who_is_in_front() };
    // The checks are made one after another, each before this is called with what it found.
    let check = |id: &'static str, what: &str, found: R<String>| c.check(id, what, found, front_now);

    check(
        "P1",
        "a Bisque Button is a UIA Button: named, focusable, invokable",
        (|| {
            let b = c.find("Cut", UIA_ButtonControlTypeId)?;
            let focusable = unsafe { b.CurrentIsKeyboardFocusable().map_err(e)?.as_bool() };
            let invoke = unsafe { b.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).is_ok() };
            if focusable && invoke {
                Ok("Button \"Cut\", IsKeyboardFocusable, Invoke pattern".into())
            } else {
                Err(format!("focusable={focusable} invoke={invoke}"))
            }
        })(),
    );

    check(
        "P2",
        "the Checkbox is a UIA CheckBox; Toggle reaches the app and the state follows",
        (|| {
            let cb = c.find("Wi-Fi", UIA_CheckBoxControlTypeId)?;
            let t = unsafe { cb.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId).map_err(e)? };
            let before = unsafe { t.CurrentToggleState().map_err(e)? };
            if before != ToggleState_Off {
                return Err(format!("starts {before:?}, expected Off"));
            }
            unsafe { t.Toggle().map_err(e)? };
            c.wait_state("wifi on", |s| s.wifi)?;
            poll(&c.ctx, || {
                let now = unsafe { t.CurrentToggleState().map_err(e)? };
                if now == ToggleState_On {
                    Ok(())
                } else {
                    Err(format!("app is on but UIA says {now:?}"))
                }
            })?;
            Ok("Off -> Toggle() -> app on, UIA On".into())
        })(),
    );

    check(
        "P3",
        "the Combobox is a UIA ComboBox; Expand shows the list with positions; Collapse hides it",
        (|| {
            let cb = c.find("Fruit", UIA_ComboBoxControlTypeId)?;
            let ec = unsafe { cb.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).map_err(e)? };
            let role = string_prop(&cb, UIA_AriaRolePropertyId);
            unsafe { ec.Expand().map_err(e)? };
            let items = poll(&c.ctx, || {
                // The page has another list, always shown: only the combobox's own options count.
                let list = c.find_now("Fruit", UIA_ListControlTypeId).ok_or("no List named \"Fruit\"")?;
                let options = c.cond(UIA_ControlTypePropertyId, VARIANT::from(UIA_ListItemControlTypeId.0))?;
                let items: Vec<_> = unsafe {
                    let found = list.FindAll(TreeScope_Descendants, &options).map_err(e)?;
                    (0..found.Length().map_err(e)?).map(|i| found.GetElement(i).map_err(e)).collect::<R<_>>()?
                };
                if items.len() == 4 {
                    Ok(items)
                } else {
                    Err(format!("{} list items, expected 4", items.len()))
                }
            })?;
            let first = &items[0];
            let (pos, size) = (int_prop(first, UIA_PositionInSetPropertyId), int_prop(first, UIA_SizeOfSetPropertyId));
            let disabled = items.iter().filter(|i| bool_prop(i, UIA_IsEnabledPropertyId) == Some(false)).count();
            let state = unsafe { ec.CurrentExpandCollapseState().map_err(e)? };
            unsafe { ec.Collapse().map_err(e)? };
            c.gone("Apple", UIA_ListItemControlTypeId)?;
            if role != "combobox" || pos != Some(1) || size != Some(4) || disabled != 1 || state != ExpandCollapseState_Expanded {
                return Err(format!("role={role:?} first item {pos:?} of {size:?}, {disabled} disabled, state {state:?}"));
            }
            Ok("role combobox; Expanded with 4 items (1 of 4 first, Blueberry disabled); Collapse removes them".into())
        })(),
    );

    check(
        "P4",
        "the announcer's live regions are exposed with LiveSetting polite and assertive",
        (|| {
            let polite = c.all(UIA_LiveSettingPropertyId, VARIANT::from(Polite.0))?.len();
            let assertive = c.all(UIA_LiveSettingPropertyId, VARIANT::from(Assertive.0))?.len();
            if polite >= 1 && assertive >= 1 {
                Ok(format!("{polite} polite, {assertive} assertive"))
            } else {
                Err(format!("{polite} polite, {assertive} assertive"))
            }
        })(),
    );

    check(
        "P5",
        "a modal Dialog: UIA Window, IsDialog, IsModal, description, focus moves inside",
        (|| {
            c.invoke("Settings")?;
            c.wait_state("dialog open", |s| s.dialog)?;
            let d = c.find("Settings", UIA_WindowControlTypeId)?;
            let is_dialog = bool_prop(&d, UIA_IsDialogPropertyId);
            let modal =
                unsafe { d.GetCurrentPatternAs::<IUIAutomationWindowPattern>(UIA_WindowPatternId).and_then(|w| w.CurrentIsModal()).map(|b| b.as_bool()).ok() };
            let desc = string_prop(&d, UIA_FullDescriptionPropertyId);
            c.wait_focus("Dark mode")?;
            if is_dialog != Some(true) || modal != Some(true) || desc != "Changes apply at once." {
                return Err(format!("IsDialog={is_dialog:?} IsModal={modal:?} description={desc:?}"));
            }
            Ok("Window \"Settings\", IsDialog, IsModal, FullDescription; focus on \"Dark mode\"".into())
        })(),
    );

    check(
        "P6",
        "under the modal, Invoke on a page button does nothing",
        (|| {
            let before = c.state().settings_presses;
            // The alert's trigger is on the page, under the open dialog.
            let _ = c.invoke("Delete file");
            std::thread::sleep(Duration::from_millis(400));
            let s = c.state();
            if s.alert || s.settings_presses != before {
                return Err("the page reacted under the modal".into());
            }
            if !s.dialog {
                return Err("the press on the page closed the dialog".into());
            }
            Ok("ignored (aria-modal inertness reaches UIA)".into())
        })(),
    );

    check(
        "P7",
        "closing the dialog returns focus to its trigger",
        (|| {
            c.invoke("Close")?;
            c.wait_state("dialog closed", |s| !s.dialog)?;
            c.gone("Settings", UIA_WindowControlTypeId)?;
            c.wait_focus("Settings")?;
            Ok("dialog gone; focus on \"Settings\"".into())
        })(),
    );

    check(
        "P8",
        "an Alert dialog: role alertdialog, its message as description, focus inside",
        (|| {
            c.invoke("Delete file")?;
            c.wait_state("alert open", |s| s.alert)?;
            let d = c.find("Delete file?", UIA_WindowControlTypeId)?;
            let role = string_prop(&d, UIA_AriaRolePropertyId);
            let desc = string_prop(&d, UIA_FullDescriptionPropertyId);
            c.wait_focus("Cancel")?;
            c.invoke("Delete")?;
            c.wait_state("deleted", |s| s.deleted && !s.alert)?;
            if role != "alertdialog" || desc != "This can't be undone." {
                return Err(format!("role={role:?} description={desc:?}"));
            }
            Ok("alertdialog with FullDescription; focus on \"Cancel\"; Delete works".into())
        })(),
    );

    // Phase 2, group 1 (0015).
    let toggle = |name: &str, want_role: &str, flag: fn(&Shared) -> bool| -> R<String> {
        let b = c.find(name, UIA_ButtonControlTypeId)?;
        let role = string_prop(&b, UIA_AriaRolePropertyId);
        let t = unsafe { b.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId).map_err(e)? };
        if unsafe { t.CurrentToggleState().map_err(e)? } != ToggleState_Off {
            return Err("does not start Off".into());
        }
        unsafe { t.Toggle().map_err(e)? };
        c.wait_state(name, flag)?;
        poll(&c.ctx, || if unsafe { t.CurrentToggleState().map_err(e)? } == ToggleState_On { Ok(()) } else { Err("app on, UIA not On".into()) })?;
        if role != want_role {
            return Err(format!("AriaRole {role:?}, expected {want_role:?}"));
        }
        Ok(format!("Button, AriaRole {role:?}, Off -> Toggle() -> app on, UIA On"))
    };
    check("P9", "a ToggleButton is a UIA Button with the Toggle pattern", toggle("Bold", "button", |s| s.bold));
    check("P10", "a Switch is a UIA Button with AriaRole switch and the Toggle pattern", toggle("Bluetooth", "switch", |s| s.bluetooth));

    check(
        "P11",
        "a RadioGroup is a UIA Group of RadioButtons; SelectionItem.Select checks one",
        (|| {
            let g = c.find("Size", UIA_GroupControlTypeId)?;
            let role = string_prop(&g, UIA_AriaRolePropertyId);
            let m = c.find("Medium", UIA_RadioButtonControlTypeId)?;
            let (pos, size) = (int_prop(&m, UIA_PositionInSetPropertyId), int_prop(&m, UIA_SizeOfSetPropertyId));
            let si = unsafe { m.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).map_err(e)? };
            unsafe { si.Select().map_err(e)? };
            c.wait_state("size medium", |s| s.size == Some("m"))?;
            poll(&c.ctx, || if unsafe { si.CurrentIsSelected().map_err(e)?.as_bool() } { Ok(()) } else { Err("app has Medium, UIA IsSelected false".into()) })?;
            let small = c.find("Small", UIA_RadioButtonControlTypeId)?;
            let small_si = unsafe { small.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).map_err(e)? };
            let small_sel = unsafe { small_si.CurrentIsSelected().map_err(e)?.as_bool() };
            if role != "radiogroup" || pos != Some(2) || size != Some(3) || small_sel {
                return Err(format!("group role {role:?}, Medium {pos:?} of {size:?}, Small selected={small_sel}"));
            }
            Ok("Group radiogroup; Medium 2 of 3; Select() -> app Medium, IsSelected; Small not".into())
        })(),
    );

    check(
        "P12",
        "a Link is a UIA Hyperlink: Invoke follows it, Value gives the URL",
        (|| {
            let l = c.find("Docs", UIA_HyperlinkControlTypeId)?;
            let v = unsafe { l.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).map_err(e)? };
            let url = unsafe { v.CurrentValue().map_err(e)?.to_string() };
            let inv = unsafe { l.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).map_err(e)? };
            unsafe { inv.Invoke().map_err(e)? };
            c.wait_state("docs followed", |s| s.docs == 1)?;
            if url != "https://example.com/docs" {
                return Err(format!("Value {url:?}"));
            }
            Ok("Hyperlink; Value is the URL; Invoke() follows once".into())
        })(),
    );

    // Phase 2, group 2 (0016).
    check(
        "P13",
        "Tabs are a UIA Tab of TabItems; SelectionItem.Select picks one; the panel follows",
        (|| {
            let list = c.find("Sections", UIA_TabControlTypeId)?;
            let role = string_prop(&list, UIA_AriaRolePropertyId);
            let beta = c.find("Beta", UIA_TabItemControlTypeId)?;
            let (pos, size) = (int_prop(&beta, UIA_PositionInSetPropertyId), int_prop(&beta, UIA_SizeOfSetPropertyId));
            let si = unsafe { beta.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).map_err(e)? };
            unsafe { si.Select().map_err(e)? };
            c.wait_state("section b", |s| s.section == Some("b"))?;
            poll(&c.ctx, || if unsafe { si.CurrentIsSelected().map_err(e)?.as_bool() } { Ok(()) } else { Err("app on Beta, UIA IsSelected false".into()) })?;
            if role != "tablist" || pos != Some(2) || size != Some(3) {
                return Err(format!("role {role:?}, Beta {pos:?} of {size:?}"));
            }
            Ok("Tab (tablist); Beta 2 of 3; Select() -> app Beta, IsSelected".into())
        })(),
    );

    check(
        "P14",
        "a Toolbar is a UIA ToolBar; its buttons work through Invoke",
        (|| {
            let tb = c.find("Format", UIA_ToolBarControlTypeId)?;
            let role = string_prop(&tb, UIA_AriaRolePropertyId);
            c.invoke("Copy")?;
            c.wait_state("copied", |s| s.copies == 1)?;
            if role != "toolbar" {
                return Err(format!("AriaRole {role:?}"));
            }
            Ok("ToolBar (toolbar); Invoke on Copy reaches the app once".into())
        })(),
    );

    check(
        "P15",
        "a Disclosure trigger has the ExpandCollapse pattern; Expand and Collapse reach the app",
        (|| {
            let b = c.find("Details", UIA_ButtonControlTypeId)?;
            let ec = unsafe { b.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).map_err(e)? };
            if unsafe { ec.CurrentExpandCollapseState().map_err(e)? } != ExpandCollapseState_Collapsed {
                return Err("does not start Collapsed".into());
            }
            unsafe { ec.Expand().map_err(e)? };
            c.wait_state("details open", |s| s.details)?;
            poll(&c.ctx, || {
                if unsafe { ec.CurrentExpandCollapseState().map_err(e)? } == ExpandCollapseState_Expanded {
                    Ok(())
                } else {
                    Err("app open, UIA not Expanded".into())
                }
            })?;
            unsafe { ec.Collapse().map_err(e)? };
            c.wait_state("details closed", |s| !s.details)?;
            Ok("Collapsed -> Expand() -> app open, Expanded -> Collapse() -> closed".into())
        })(),
    );

    check(
        "P16",
        "a Separator is a UIA Separator",
        (|| {
            let all = c.all(UIA_ControlTypePropertyId, VARIANT::from(UIA_SeparatorControlTypeId.0))?;
            if all.is_empty() {
                return Err("no Separator element".into());
            }
            Ok(format!("{} Separator element(s)", all.len()))
        })(),
    );

    // Phase 2, group 3 (0017).
    check(
        "P17",
        "a Slider is a UIA Slider with RangeValue; SetValue reaches the app, snapped",
        (|| {
            let el = c.find("Volume", UIA_SliderControlTypeId)?;
            let rv = unsafe { el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId).map_err(e)? };
            let (min, max, small, large) = unsafe {
                (rv.CurrentMinimum().map_err(e)?, rv.CurrentMaximum().map_err(e)?, rv.CurrentSmallChange().map_err(e)?, rv.CurrentLargeChange().map_err(e)?)
            };
            if (min, max, small, large) != (0.0, 100.0, 1.0, 10.0) {
                return Err(format!("min {min} max {max} small {small} large {large}"));
            }
            unsafe { rv.SetValue(40.4).map_err(e)? };
            c.wait_state("volume 40", |s| s.volume == 40.0)?;
            poll(&c.ctx, || if unsafe { rv.CurrentValue().map_err(e)? } == 40.0 { Ok(()) } else { Err("app at 40, UIA Value not".into()) })?;
            Ok("Slider; RangeValue 0..100, small 1, large 10; SetValue(40.4) -> app 40, Value 40".into())
        })(),
    );

    check(
        "P18",
        "a NumberField is a UIA Spinner with RangeValue; SetValue snaps; its buttons Invoke",
        (|| {
            let el = c.find("Quantity", UIA_SpinnerControlTypeId)?;
            let role = string_prop(&el, UIA_AriaRolePropertyId);
            // The field starts empty, and AccessKit offers no RangeValue without a value.
            c.invoke("Increase Quantity")?;
            c.wait_state("a first quantity", |s| s.qty.is_some())?;
            let rv = poll(&c.ctx, || unsafe {
                el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId).map_err(|_| "no RangeValue".to_owned())
            })?;
            unsafe { rv.SetValue(6.7).map_err(e)? };
            c.wait_state("qty 7", |s| s.qty == Some(7.0))?;
            c.invoke("Increase Quantity")?;
            c.wait_state("qty 8", |s| s.qty == Some(8.0))?;
            let (min, max) = unsafe { (rv.CurrentMinimum().map_err(e)?, rv.CurrentMaximum().map_err(e)?) };
            if role != "spinbutton" || (min, max) != (0.0, 10.0) {
                return Err(format!("role {role:?}, {min}..{max}"));
            }
            Ok("Spinner (spinbutton) 0..10; SetValue(6.7) -> 7; Invoke Increase -> 8".into())
        })(),
    );

    check(
        "P19",
        "a ProgressBar is a UIA ProgressBar with a read-only RangeValue",
        (|| {
            let el = c.find("Upload", UIA_ProgressBarControlTypeId)?;
            let rv = unsafe { el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId).map_err(e)? };
            let (v, ro) = unsafe { (rv.CurrentValue().map_err(e)?, rv.CurrentIsReadOnly().map_err(e)?.as_bool()) };
            let role = string_prop(&el, UIA_AriaRolePropertyId);
            if v != 40.0 || !ro || role != "progressbar" {
                return Err(format!("value {v}, read-only {ro}, role {role:?}"));
            }
            Ok("ProgressBar (progressbar); Value 40; IsReadOnly".into())
        })(),
    );

    check(
        "P20",
        "a Dialog trigger: haspopup=dialog, and expanded while its dialog is open",
        (|| {
            let state = |el: &IUIAutomationElement| -> R<ExpandCollapseState> {
                let ec = unsafe { el.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).map_err(e)? };
                unsafe { ec.CurrentExpandCollapseState().map_err(e) }
            };
            let t = c.find("Settings", UIA_ButtonControlTypeId)?;
            let aria = string_prop(&t, UIA_AriaPropertiesPropertyId);
            if !aria.contains("haspopup=dialog") {
                return Err(format!("AriaProperties {aria:?}"));
            }
            let closed = state(&t)?;
            c.invoke("Settings")?;
            c.wait_state("dialog open", |s| s.dialog)?;
            c.find("Settings", UIA_WindowControlTypeId)?;
            let open = state(&c.find("Settings", UIA_ButtonControlTypeId)?)?;
            c.invoke("Close")?;
            c.wait_state("dialog closed", |s| !s.dialog)?;
            c.wait_focus("Settings")?;
            if closed != ExpandCollapseState_Collapsed || open != ExpandCollapseState_Expanded {
                return Err(format!("closed {closed:?}, open {open:?}"));
            }
            Ok("haspopup=dialog; Collapsed, Expanded while open, focus back".into())
        })(),
    );

    check(
        "P21",
        "a toast: in a \"Notifications\" region, a dialog named by its text; Invoke on its action closes it",
        (|| {
            c.find("Notifications", UIA_GroupControlTypeId)?;
            let t = c.find("Welcome back", UIA_WindowControlTypeId)?;
            let role = string_prop(&t, UIA_AriaRolePropertyId);
            if role != "dialog" {
                return Err(format!("role {role:?}"));
            }
            c.invoke("Dismiss")?;
            c.wait_state("toast closed", |s| s.toasts == 0)?;
            c.gone("Notifications", UIA_GroupControlTypeId)?;
            Ok("Group \"Notifications\" > Window \"Welcome back\" (dialog); Dismiss closes it".into())
        })(),
    );

    // Phase 2, group 5 (0020, 0022, 0023, 0026).
    let expand_state = |el: &IUIAutomationElement| -> R<ExpandCollapseState> {
        let ec = unsafe { el.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).map_err(e)? };
        unsafe { ec.CurrentExpandCollapseState().map_err(e) }
    };
    let haspopup_menu = |el: &IUIAutomationElement| -> R<()> {
        let aria = string_prop(el, UIA_AriaPropertiesPropertyId);
        if aria.contains("haspopup=menu") {
            Ok(())
        } else {
            Err(format!("AriaProperties {aria:?}, expected haspopup=menu"))
        }
    };

    check(
        "P22",
        "a MenuButton: haspopup=menu; Expand opens a UIA Menu of MenuItems, Expanded; choosing closes it",
        (|| {
            let t = c.find("Actions", UIA_ButtonControlTypeId)?;
            haspopup_menu(&t)?;
            let closed = expand_state(&t)?;
            activate(&t)?;
            let menu = c.find("Actions", UIA_MenuControlTypeId)?;
            let role = string_prop(&menu, UIA_AriaRolePropertyId);
            c.wait_focus("Duplicate")?;
            let open = expand_state(&t)?;
            let first = c.find("Duplicate", UIA_MenuItemControlTypeId)?;
            let (pos, size) = (int_prop(&first, UIA_PositionInSetPropertyId), int_prop(&first, UIA_SizeOfSetPropertyId));
            activate(&first)?;
            c.wait_state("Duplicate chosen", |s| s.chosen == ["Duplicate"])?;
            c.gone("Actions", UIA_MenuControlTypeId)?;
            c.wait_focus("Actions")?;
            if role != "menu" || closed != ExpandCollapseState_Collapsed || open != ExpandCollapseState_Expanded || (pos, size) != (Some(1), Some(3)) {
                return Err(format!("role {role:?}, closed {closed:?}, open {open:?}, first {pos:?} of {size:?}"));
            }
            Ok("haspopup=menu; Collapsed -> Expand() -> Menu, Expanded, focus on item 1 of 3; Invoke chooses, closes, focus back".into())
        })(),
    );

    check(
        "P23",
        "a checkbox menu item has role menuitemcheckbox and the Toggle pattern",
        (|| {
            activate(&c.find("Actions", UIA_ButtonControlTypeId)?)?;
            c.wait_focus("Duplicate")?;
            let w = c.find("Word wrap", UIA_CheckBoxControlTypeId)?;
            let role = string_prop(&w, UIA_AriaRolePropertyId);
            let t = unsafe { w.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId).map_err(e)? };
            let before = unsafe { t.CurrentToggleState().map_err(e)? };
            unsafe { t.Toggle().map_err(e)? };
            c.wait_state("word wrap on", |s| s.word_wrap)?;
            c.gone("Actions", UIA_MenuControlTypeId)?;
            if role != "menuitemcheckbox" || before != ToggleState_Off {
                return Err(format!("role {role:?}, starts {before:?}"));
            }
            Ok("menuitemcheckbox, Off -> Toggle() -> app on, menu closed".into())
        })(),
    );

    check(
        "P24",
        "a submenu item: haspopup=menu, ExpandCollapse; Expand opens its Menu; choosing closes both",
        (|| {
            activate(&c.find("Actions", UIA_ButtonControlTypeId)?)?;
            let share = c.find("Share", UIA_MenuItemControlTypeId)?;
            haspopup_menu(&share)?;
            let closed = expand_state(&share)?;
            activate(&share)?;
            c.find("Share", UIA_MenuControlTypeId)?;
            c.wait_focus("Email")?;
            let open = expand_state(&share)?;
            activate(&c.find("Email", UIA_MenuItemControlTypeId)?)?;
            c.wait_state("Email chosen", |s| s.chosen.last() == Some(&"Email"))?;
            c.gone("Share", UIA_MenuControlTypeId)?;
            c.gone("Actions", UIA_MenuControlTypeId)?;
            if closed != ExpandCollapseState_Collapsed || open != ExpandCollapseState_Expanded {
                return Err(format!("closed {closed:?}, open {open:?}"));
            }
            Ok("haspopup=menu; Collapsed -> Expand() -> Menu \"Share\", Expanded; Email closes both".into())
        })(),
    );

    check(
        "P25",
        "a ContextMenu: Shift+F10 on its target, focused through UIA, opens a UIA Menu",
        (|| {
            // AccessKit's Windows adapter doesn't implement ShowContextMenu, so on Windows the
            // keys are the way in: focus the target as a screen reader does, then press them.
            let t = c.find("Canvas", UIA_ButtonControlTypeId)?;
            unsafe { t.SetFocus().map_err(e)? };
            c.wait_focus("Canvas")?;
            c.press(egui::Modifiers::SHIFT, egui::Key::F10)?;
            c.find("Canvas actions", UIA_MenuControlTypeId)?;
            c.wait_focus("Paste")?;
            activate(&c.find("Paste", UIA_MenuItemControlTypeId)?)?;
            c.wait_state("Paste chosen", |s| s.chosen.last() == Some(&"Paste"))?;
            c.gone("Canvas actions", UIA_MenuControlTypeId)?;
            Ok("SetFocus(), Shift+F10 -> Menu \"Canvas actions\", focus on Paste; Invoke chooses".into())
        })(),
    );

    check(
        "P26",
        "a Menubar is a UIA MenuBar of MenuItems that open Menus",
        (|| {
            let bar = c.find("App", UIA_MenuBarControlTypeId)?;
            let role = string_prop(&bar, UIA_AriaRolePropertyId);
            let file = c.find("File", UIA_MenuItemControlTypeId)?;
            haspopup_menu(&file)?;
            let closed = expand_state(&file)?;
            activate(&file)?;
            c.find("File", UIA_MenuControlTypeId)?;
            c.wait_focus("Quit")?;
            let open = expand_state(&file)?;
            activate(&c.find("Quit", UIA_MenuItemControlTypeId)?)?;
            c.wait_state("Quit chosen", |s| s.chosen.last() == Some(&"Quit"))?;
            c.wait_focus("File")?;
            if role != "menubar" || closed != ExpandCollapseState_Collapsed || open != ExpandCollapseState_Expanded {
                return Err(format!("role {role:?}, closed {closed:?}, open {open:?}"));
            }
            Ok("MenuBar (menubar); File: haspopup=menu, Expanded while open; Quit closes it, focus back".into())
        })(),
    );

    check(
        "P27",
        "a multiple ListBox: a UIA List whose ListItems select, deselect and take focus",
        (|| {
            let list = c.find("Colours", UIA_ListControlTypeId)?;
            let role = string_prop(&list, UIA_AriaRolePropertyId);
            let multiple = unsafe {
                let p = list.GetCurrentPatternAs::<IUIAutomationSelectionPattern>(UIA_SelectionPatternId).map_err(e)?;
                p.CurrentCanSelectMultiple().map_err(e)?.as_bool()
            };
            let blue = c.find("Blue", UIA_ListItemControlTypeId)?;
            let (pos, size) = (int_prop(&blue, UIA_PositionInSetPropertyId), int_prop(&blue, UIA_SizeOfSetPropertyId));
            let item = unsafe { blue.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).map_err(e)? };
            unsafe { item.AddToSelection().map_err(e)? };
            c.wait_state("Blue selected", |s| !s.colours.is_empty())?;
            c.wait_focus("Blue")?;
            unsafe { item.RemoveFromSelection().map_err(e)? };
            c.wait_state("Blue deselected", |s| s.colours.is_empty())?;
            let red = c.find("Red", UIA_ListItemControlTypeId)?;
            unsafe { red.SetFocus().map_err(e)? };
            c.wait_focus("Red")?;
            if role != "listbox" || !multiple || (pos, size) != (Some(3), Some(3)) {
                return Err(format!("role {role:?}, multiple {multiple}, Blue {pos:?} of {size:?}"));
            }
            Ok("List (listbox), multiple; Blue 3 of 3: AddToSelection/RemoveFromSelection reach the app; SetFocus moves to Red".into())
        })(),
    );

    check(
        "P28",
        "a Select is a UIA ComboBox with its value; Expand opens a List, choosing closes it",
        (|| {
            let t = c.find("Theme colour", UIA_ComboBoxControlTypeId)?;
            let closed = expand_state(&t)?;
            activate(&t)?;
            c.find("Theme colour", UIA_ListControlTypeId)?;
            c.wait_focus("Red")?;
            let open = expand_state(&t)?;
            // "Green" is also in the other list: the one in the select's list.
            let list = c.find("Theme colour", UIA_ListControlTypeId)?;
            let green = unsafe {
                let name = c.cond(UIA_NamePropertyId, VARIANT::from(BSTR::from("Green")))?;
                list.FindFirst(TreeScope_Descendants, &name).map_err(e)?
            };
            unsafe { green.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.Select()).map_err(e)? };
            c.wait_state("Green chosen", |s| s.theme == Some("green"))?;
            c.gone("Theme colour", UIA_ListControlTypeId)?;
            c.wait_focus("Theme colour")?;
            let value = string_prop(&c.find("Theme colour", UIA_ComboBoxControlTypeId)?, UIA_ValueValuePropertyId);
            if closed != ExpandCollapseState_Collapsed || open != ExpandCollapseState_Expanded || value != "Green" {
                return Err(format!("closed {closed:?}, open {open:?}, value {value:?}"));
            }
            Ok("ComboBox, Collapsed -> Expand() -> List, focus on Red; Select() on Green: value Green, closed, focus back".into())
        })(),
    );

    check(
        "P29",
        "a multiple Combobox: its List takes several, stays open, and the input is described by the choice",
        (|| {
            // A `Selection` also has an anchor, so compare the chosen keys.
            let colours = Collection::new(["red", "green", "blue"].map(|k| Item::new(k, k)).to_vec());
            let chosen = |s: &bisque_ui::core::Selection<&'static str>| s.keys_in_order(&colours, &SelectionConfig::MULTIPLE).copied().collect::<Vec<_>>();
            let input = c.find("Palette", UIA_ComboBoxControlTypeId)?;
            activate(&input)?;
            let list = c.find("Palette", UIA_ListControlTypeId)?;
            let multiple = unsafe {
                let p = list.GetCurrentPatternAs::<IUIAutomationSelectionPattern>(UIA_SelectionPatternId).map_err(e)?;
                p.CurrentCanSelectMultiple().map_err(e)?.as_bool()
            };
            let add = |name: &str| -> R<()> {
                unsafe {
                    let cond = c.cond(UIA_NamePropertyId, VARIANT::from(BSTR::from(name)))?;
                    let option = list.FindFirst(TreeScope_Descendants, &cond).map_err(e)?;
                    option.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.AddToSelection()).map_err(e)
                }
            };
            add("Red")?;
            c.wait_state("Red chosen", |s| chosen(&s.palette) == ["red"])?;
            add("Blue")?;
            c.wait_state("Red and Blue chosen", |s| chosen(&s.palette) == ["red", "blue"])?;
            let open = expand_state(&input)?;
            let description = string_prop(&input, UIA_FullDescriptionPropertyId);
            unsafe { input.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).and_then(|p| p.Collapse()).map_err(e)? };
            c.gone("Palette", UIA_ListControlTypeId)?;
            if !multiple || open != ExpandCollapseState_Expanded || description != "Red, Blue" {
                return Err(format!("multiple {multiple}, {open:?}, description {description:?}"));
            }
            Ok("CanSelectMultiple; AddToSelection on Red and Blue: both chosen, still open; FullDescription \"Red, Blue\"; Collapse closes".into())
        })(),
    );

    check(
        "P30",
        "an Autocomplete: a suggestion is invoked, not selected, and fills in the value",
        (|| {
            let input = c.find("Search", UIA_ComboBoxControlTypeId)?;
            activate(&input)?;
            let list = c.find("Search", UIA_ListControlTypeId)?;
            let option = unsafe {
                let cond = c.cond(UIA_NamePropertyId, VARIANT::from(BSTR::from("Green")))?;
                list.FindFirst(TreeScope_Descendants, &cond).map_err(e)?
            };
            let selectable = unsafe { option.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) }.is_ok();
            unsafe { option.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).and_then(|p| p.Invoke()).map_err(e)? };
            c.wait_state("Green filled in", |s| s.search == "Green")?;
            c.gone("Search", UIA_ListControlTypeId)?;
            let value = string_prop(&c.find("Search", UIA_ComboBoxControlTypeId)?, UIA_ValueValuePropertyId);
            if selectable || value != "Green" {
                return Err(format!("a selection item: {selectable}, value {value:?}"));
            }
            Ok("ComboBox; Expand opens the List; Invoke on Green: value Green, closed; no SelectionItem pattern".into())
        })(),
    );

    check(
        "P31",
        "a ScrollArea is a named Pane, and an item beyond its edge scrolls into view",
        (|| {
            let pane = c.find("History", UIA_PaneControlTypeId)?;
            let bars = unsafe {
                let cond = c.cond(UIA_ControlTypePropertyId, VARIANT::from(UIA_ScrollBarControlTypeId.0))?;
                pane.FindAll(TreeScope_Descendants, &cond).and_then(|a| a.Length()).map_err(e)?
            };
            let inside = |el: &IUIAutomationElement| -> R<bool> {
                let (a, b) = unsafe { (pane.CurrentBoundingRectangle().map_err(e)?, el.CurrentBoundingRectangle().map_err(e)?) };
                Ok(b.top >= a.top - 1 && b.bottom <= a.bottom + 1 && b.bottom > b.top)
            };
            // AccessKit offers the items in view and the next one beyond the edge.
            let mut next = None;
            for i in 1..=30 {
                let Some(el) = c.find_now(&format!("Entry {i}"), UIA_ButtonControlTypeId) else { break };
                if !inside(&el)? {
                    next = Some((i, el));
                    break;
                }
            }
            let (i, el) = next.ok_or("no entry beyond the edge")?;
            unsafe { el.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId).and_then(|p| p.ScrollIntoView()).map_err(e)? };
            c.wait_state("it scrolled", |s| s.history > 0.0)?;
            poll(&c.ctx, || if inside(&el)? { Ok(()) } else { Err(format!("Entry {i} is still out of view")) })?;
            if bars != 0 {
                return Err(format!("{bars} scroll bars in the tree"));
            }
            Ok(format!("Pane \"History\", no ScrollBar elements; ScrollItem.ScrollIntoView on Entry {i}: in view"))
        })(),
    );

    check(
        "P32",
        "a Tree: UIA Tree and TreeItems that expand, collapse, select and take focus, with their level",
        (|| {
            c.find("Project files", UIA_TreeControlTypeId)?;
            let src = c.find("src", UIA_TreeItemControlTypeId)?;
            let ec = unsafe { src.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).map_err(e)? };
            let closed = expand_state(&src)?;
            unsafe { ec.Expand().map_err(e)? };
            c.wait_state("src open", |s| s.open.contains(&"src"))?;
            c.wait_focus("src")?;
            let main = c.find("main.rs", UIA_TreeItemControlTypeId)?;
            let place = |el: &IUIAutomationElement| [UIA_LevelPropertyId, UIA_PositionInSetPropertyId, UIA_SizeOfSetPropertyId].map(|p| int_prop(el, p));
            let (at_root, at_child) = (place(&src), place(&main));
            // An end node has the pattern on Windows, but nothing to expand.
            let end = expand_state(&main).unwrap_or(ExpandCollapseState_LeafNode);
            unsafe { main.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.Select()).map_err(e)? };
            c.wait_state("main.rs chosen", |s| s.file == Some("main"))?;
            c.wait_focus("main.rs")?;
            unsafe { ec.Collapse().map_err(e)? };
            c.wait_state("src closed", |s| !s.open.contains(&"src"))?;
            c.wait_focus("src")?;
            c.gone("main.rs", UIA_TreeItemControlTypeId)?;
            if closed != ExpandCollapseState_Collapsed || end != ExpandCollapseState_LeafNode {
                return Err(format!("closed {closed:?}, end node {end:?}"));
            }
            if (at_root, at_child) != ([Some(1), Some(1), Some(2)], [Some(2), Some(2), Some(2)]) {
                return Err(format!("src {at_root:?}, main.rs {at_child:?} (level, position, size)"));
            }
            Ok("Tree; src level 1, 1 of 2; main.rs level 2, 2 of 2: Expand, Select and Collapse reach the app; focus goes to src when it closes".into())
        })(),
    );

    check(
        "P33",
        "a Grid: UIA DataGrid; its header sorts through Invoke, and a cell selects its row and takes focus",
        (|| {
            c.find("Team", UIA_DataGridControlTypeId)?;
            let role = UIA_DataItemControlTypeId;
            let header = c.find("Job", role)?;
            let aria = |el: &IUIAutomationElement| string_prop(el, UIA_AriaPropertiesPropertyId);
            let before = aria(&header);
            activate(&header)?;
            c.wait_state("sorted by job", |s| s.order.is_some_and(|o| o.column == 1 && !o.descending))?;
            c.wait_focus("Job")?;
            let sorted = poll(&c.ctx, || Some(aria(&header)).filter(|a| a.contains("sort=ascending")).ok_or(format!("the header says {:?}", aria(&header))))?;
            let cell = c.find("Manager", role)?;
            let role_name = string_prop(&cell, UIA_AriaRolePropertyId);
            unsafe { cell.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.Select()).map_err(e)? };
            c.wait_state("the manager's row chosen", |s| s.member == Some("Manager"))?;
            c.wait_focus("Manager")?;
            let said = string_prop(&cell, UIA_FullDescriptionPropertyId);
            if role_name != "gridcell" || before.contains("sort=") || !said.contains("Cleo") {
                return Err(format!("the cell is a {role_name:?} described as {said:?}; the header said {before:?} before"));
            }
            Ok(format!("DataGrid; header after Invoke: {sorted}; SelectionItem.Select on Manager chooses the row; described as {said:?}"))
        })(),
    );

    check(
        "P34",
        "a TagGroup: UIA DataGrid; a tag is chosen, and its button removes it and moves on",
        (|| {
            c.find("Labels", UIA_DataGridControlTypeId)?;
            let tag = c.find("Urgent", UIA_DataItemControlTypeId)?;
            let said = string_prop(&tag, UIA_FullDescriptionPropertyId);
            unsafe { tag.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).and_then(|p| p.AddToSelection()).map_err(e)? };
            c.wait_state("Urgent chosen", |s| !s.marked.is_empty())?;
            c.wait_focus("Urgent")?;
            activate(&c.find("Remove Urgent", UIA_ButtonControlTypeId)?)?;
            c.wait_state("Urgent removed", |s| s.removed == ["urgent"])?;
            c.gone("Urgent", UIA_DataItemControlTypeId)?;
            c.wait_focus("Later")?;
            if !said.contains("Press Delete") {
                return Err(format!("described as {said:?}"));
            }
            Ok(format!("DataGrid of DataItems described as {said:?}; AddToSelection chooses; Invoke on \"Remove Urgent\" removes it and focus goes to Later"))
        })(),
    );

    check(
        "P35",
        "a SearchList: a UIA Edit (searchbox) that controls its List; the arrows move among the ListItems, Invoke runs one",
        (|| {
            let field = c.find("Commands", UIA_EditControlTypeId)?;
            let role = string_prop(&field, UIA_AriaRolePropertyId);
            let list = c.find("Commands", UIA_ListControlTypeId)?;
            let controls = unsafe {
                let all = field.CurrentControllerFor().map_err(e)?;
                all.Length().map_err(e)? == 1 && c.uia.CompareElements(&all.GetElement(0).map_err(e)?, &list).map_err(e)?.as_bool()
            };
            // The field keeps the keyboard; what has the focus for a screen reader is the current option.
            unsafe { field.SetFocus().map_err(e)? };
            c.wait_focus("New note")?;
            c.press(egui::Modifiers::NONE, egui::Key::ArrowDown)?;
            c.wait_focus("Open note")?;
            let option = c.find("Open note", UIA_ListItemControlTypeId)?;
            let (pos, size) = (int_prop(&option, UIA_PositionInSetPropertyId), int_prop(&option, UIA_SizeOfSetPropertyId));
            let selectable = unsafe { option.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) }.is_ok();
            unsafe { option.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).and_then(|p| p.Invoke()).map_err(e)? };
            c.wait_state("Open note ran", |s| s.ran == ["open"])?;
            c.wait_focus("Open note")?;
            if role != "searchbox" || !controls || (pos, size) != (Some(2), Some(3)) || selectable {
                return Err(format!("role {role:?}, controls its list: {controls}, Open note {pos:?} of {size:?}, a selection item: {selectable}"));
            }
            Ok("Edit (searchbox), ControllerFor its List; focus on New note, after Down on Open note, 2 of 3; Invoke runs it once, focus stays".into())
        })(),
    );

    check(
        "P36",
        "a Combobox option wider than its field: the List is as wide, and inside the window",
        (|| {
            let field = c.find("Town", UIA_ComboBoxControlTypeId)?;
            activate(&field)?;
            let list = c.find("Town", UIA_ListControlTypeId)?;
            let option = c.find(WIDE, UIA_ListItemControlTypeId)?;
            let of = |el: &IUIAutomationElement| unsafe { el.CurrentBoundingRectangle() }.map(|r| [r.left, r.top, r.right, r.bottom]).map_err(e);
            let seen = poll(&c.ctx, || wide([of(&field)?, of(&list)?, of(&option)?, of(&c.window)?]));
            unsafe { field.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId).and_then(|p| p.Collapse()).map_err(e)? };
            c.gone("Town", UIA_ListControlTypeId)?;
            seen
        })(),
    );
}
