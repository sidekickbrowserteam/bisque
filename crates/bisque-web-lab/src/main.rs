//! Opens the lab page in Chrome and reads what a screen reader would get: the browser's own accessibility tree.
//!
//! `web-lab DIR`: `DIR` has `lab.js` and `lab_bg.wasm`. Needs `chromedriver` ($CHROMEWEBDRIVER, or in the path). The keys
//! are the browser's (WebDriver actions), not made-up events, so focus, text and default actions are real.
//!
//! `web-lab DIR firefox`: the checks in Firefox, with `geckodriver` ($GECKOWEBDRIVER, or in the path) and Firefox's own tree.
//!
//! `web-lab DIR safari`: the checks in Safari, on a Mac, after `sudo safaridriver --enable`. Without its tree.
//!
//! `web-lab DIR components`: every page of the gallery instead (`components.rs`).
//!
//! Every check runs with `egui-web-accesskit` alone and with `bisque-web`. [`CHECKS`] says what is
//! expected of each. It ends with 1 if one differs, also when something works that didn't: then the research is out of date.

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    lab::main()
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
mod components;

#[cfg(not(target_arch = "wasm32"))]
mod lab {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::process::{Child, Command, ExitCode, Stdio};
    use std::time::{Duration, Instant};

    use serde_json::{json, Value};

    type Outcome = Result<(), String>;
    /// What is checked, more options for the page, whether the crate alone passes, whether bisque-web does, and how.
    type Check = (&'static str, &'static str, bool, bool, fn(&Page) -> Outcome);

    const CHECKS: &[Check] = &[
        ("a button has its role and name, and no state", "", false, true, button),
        ("Enter and Space press a button once each", "", true, true, button_keys),
        ("a click by assistive technology presses it once", "", true, true, button_click),
        ("a checkbox says its state, and Space changes it", "", true, true, checkbox),
        ("the first Tab brings the browser's focus to the first control", "", false, true, first_tab),
        ("Tab goes the way egui goes, past the options of a list", "", false, true, tab_order),
        ("Tab leaves the app at its last control and comes back, Shift+Tab at its first", "", false, true, tab_leaves),
        ("with two apps Tab goes from one to the other, and back", "&page=two", true, true, tab_two_apps),
        ("an app that keeps Tab: from the last control to the first", "&keep", false, true, tab_kept),
        ("nothing without a name can have the focus", "", false, true, no_stray),
        ("a closed Select: value, collapsed, opens a listbox", "", false, true, select_closed),
        ("a Select by keyboard: opens, moves, chooses", "", false, true, select_keys),
        ("an open Select says which option is selected", "", false, true, select_selected),
        ("typing into a SearchList filters it, and the focus stays", "", false, true, search_types),
        ("typing faster than the app draws loses no letter", "&slow&record", false, true, types_fast),
        ("arrow keys move its current option, which the field points at", "", false, true, search_arrows),
        ("its options say their place among all 10,000", "", false, true, search_places),
        ("Enter chooses its current option", "", false, true, search_enter),
        ("an input method's composition arrives as one text", "", false, true, search_ime),
        ("the number of results is said in a live region", "", false, true, live),
        ("a dialog: modal, named, described, the page behind it gone", "", true, true, dialog_opens),
        ("Tab stays in a dialog, Escape closes it, the focus returns", "", true, true, dialog_keys),
        ("what a dialog announces isn't inert", "", false, true, dialog_live),
        ("elements lie where egui draws, scrolled, and after the scale changes", "", false, true, places),
        ("a password field: what is typed arrives, and isn't told", "&scene=hazards", true, true, password),
        ("a control that vanishes when pressed leaves the focus in the app", "&scene=hazards", true, true, vanish),
        ("one that vanishes with its key down leaves no key stuck", "&scene=hazards", false, true, flee),
        ("another window in front: a key that was down presses nothing", "", false, true, blur),
        ("two apps on a page: each has its own keys, focus and messages", "&page=two", false, true, two_apps),
        ("an app that starts in an element that isn't shown", "&page=hidden", true, true, hidden),
        ("an app in a shadow root", "&page=shadow", false, true, shadow),
        ("the page is asked to close, and stays", "", false, true, stays),
        ("without AccessKit's tree the console says so", "&scene=hazards", false, true, no_tree),
        ("by finger: the first swipe scrolls and presses nothing, a tap presses once", "&buttons=100&touch", false, true, finger),
        ("a click and Tab leave the page where it is", "&buttons=100", false, true, page_stays),
        ("install says what is wrong, and remove leaves nothing", "", true, true, errors),
    ];

    pub fn main() -> ExitCode {
        let Some(dir) = std::env::args().nth(1) else {
            eprintln!("usage: web-lab DIR [components | firefox | safari]");
            return ExitCode::from(2);
        };
        let outcome = match std::env::args().nth(2).as_deref() {
            Some("components") => components(&dir),
            Some("firefox") => other(&dir, Browser::Firefox),
            Some("safari") => other(&dir, Browser::Safari),
            _ => run(&dir),
        };
        match outcome {
            Ok(true) => ExitCode::SUCCESS,
            Ok(false) => ExitCode::FAILURE,
            Err(e) => {
                eprintln!("the lab didn't run: {e}");
                ExitCode::from(2)
            }
        }
    }

    fn components(dir: &str) -> Result<bool, String> {
        let site = serve(dir)?;
        crate::components::all(&Driver::start(Browser::Chrome)?, &site)
    }

    /// The same checks in another browser, without those that need Chrome's own protocol: an input method. What screen readers get is read from
    /// Firefox's own tree.
    fn other(dir: &str, browser: Browser) -> Result<bool, String> {
        let site = serve(dir)?;
        let driver = Driver::start(browser)?;
        // From here on it makes its tree.
        if browser == Browser::Firefox {
            driver.inside("Cc['@mozilla.org/accessibilityService;1'].getService(Ci.nsIAccessibilityService)")?;
        }
        if browser == Browser::Safari {
            // The first text typed on a Mac that has just started loses its first letters, in any field (0148).
            let p = Page::open(&driver, &format!("{site}?bisque&record"))?;
            p.js("document.getElementById('b').focus()")?;
            p.type_text("grape 12")?;
            let is = p.js("return document.activeElement.value")?;
            println!("Typed first, into a field of the page: \"grape 12\". It has {is}.\n");
        }
        println!("| Check | bisque-web in {browser:?} |\n|---|---|");
        let (mut notes, mut left_out) = (Vec::new(), 0);
        for (name, options, _, _, check) in CHECKS {
            let cell = match Page::open(&driver, &format!("{site}?bisque{options}")).and_then(|page| check(&page)) {
                Ok(()) => "yes",
                Err(why) if why == LEFT_OUT => {
                    left_out += 1;
                    "left out"
                }
                Err(why) => {
                    notes.push(format!("NOT AS EXPECTED, {browser:?}: {name}: {why}"));
                    "**no**"
                }
            };
            println!("| {name} | {cell} |");
        }
        println!("\n{}", notes.join("\n"));
        // Else a fault of the lab could leave out everything.
        need(left_out < if browser == Browser::Safari { 13 } else { 3 }, || format!("{left_out} of {} checks were left out", CHECKS.len()))?;
        Ok(notes.is_empty())
    }

    fn run(dir: &str) -> Result<bool, String> {
        let site = serve(dir)?;
        let driver = Driver::start(Browser::Chrome)?;
        let mut as_expected = true;
        println!("| Check | egui-web-accesskit alone | bisque-web |\n|---|---|---|");
        let mut notes = Vec::new();
        for (name, options, alone, with, check) in CHECKS {
            let mut cells = Vec::new();
            for (mode, expected) in [("alone", alone), ("bisque", with)] {
                let outcome = Page::open(&driver, &format!("{site}?{mode}{options}")).and_then(|page| check(&page));
                if outcome.is_ok() != *expected {
                    as_expected = false;
                    notes.push(format!("NOT AS EXPECTED, {mode}: {name}"));
                }
                cells.push(if outcome.is_ok() { "yes" } else { "**no**" });
                if let Err(why) = outcome {
                    notes.push(format!("{mode}: {name}: {why}"));
                }
            }
            println!("| {name} | {} |", cells.join(" | "));
        }
        println!("\n{}", notes.join("\n"));
        println!("\n| Buttons | Mode | Nodes in the tree | Elements | First update, ms | Nothing changed, ms |\n|---|---|---|---|---|---|");
        for buttons in [0, 100, 1000, 3000] {
            for mode in ["alone", "bisque"] {
                println!("{}", cost(&driver, &site, mode, buttons)?);
            }
        }
        println!("\n| 1,000 rows, all with another text in each frame | ms |\n|---|---|");
        for mode in ["alone", "bisque"] {
            println!("{}", changing(&driver, &site, mode)?);
        }
        Ok(as_expected)
    }

    // The checks.

    fn need(ok: bool, what: impl FnOnce() -> String) -> Outcome {
        ok.then_some(()).ok_or_else(what)
    }

    fn button(p: &Page) -> Outcome {
        let b = p.node("button", "Save")?;
        let state: Vec<&str> = ["expanded", "pressed", "checked"].into_iter().filter(|s| b.prop(s).is_some()).collect();
        need(state.is_empty(), || format!("it also says {state:?}"))?;
        need(p.all("StaticText", "Save").len() <= 1, || "its text is there a second time".into())
    }

    fn button_keys(p: &Page) -> Outcome {
        p.focus("Save")?;
        p.keys(&[ENTER])?;
        p.until("one press after Enter", |s| s["saves"] == 1)?;
        p.keys(&[" "])?;
        p.until("two after Space", |s| s["saves"] == 2)?;
        p.rest()?;
        need(p.state()?["saves"] == 2, || "pressed more than once".into())
    }

    fn button_click(p: &Page) -> Outcome {
        p.js("D.querySelector('[data-egui-accesskit] [aria-label=\"Save\"]').click()")?;
        p.until("a press", |s| s["saves"] == 1)?;
        p.rest()?;
        need(p.state()?["saves"] == 1, || "pressed more than once".into())
    }

    fn checkbox(p: &Page) -> Outcome {
        let checked = || p.node("checkbox", "Wi-Fi").map(|n| n.prop("checked").unwrap_or_default());
        need(checked()? == "false", || "not unchecked at first".into())?;
        p.focus("Wi-Fi")?;
        p.keys(&[" "])?;
        p.until("the box checked", |s| s["wifi"] == true)?;
        p.rest()?;
        need(checked()? == "true", || "the tree doesn't say it is checked".into())
    }

    fn first_tab(p: &Page) -> Outcome {
        // As a page is opened: eframe takes the focus.
        p.keys(&[TAB])?;
        p.rest()?;
        need(p.active()? == "Save", || format!("the browser's focus is on {:?}", p.active().unwrap_or_default()))
    }

    fn tab_order(p: &Page) -> Outcome {
        p.focus("Save")?;
        for next in ["Wi-Fi", "Fruit", "Rename", "Commands", "Last"] {
            p.keys(&[TAB])?;
            p.rest()?;
            need(p.active()? == next, || format!("{:?} instead of {next:?}", p.active().unwrap_or_default()))?;
        }
        p.keys(&[SHIFT, TAB])?;
        p.rest()?;
        need(p.active()? == "Commands", || format!("Shift+Tab went to {:?}", p.active().unwrap_or_default()))
    }

    /// Press Tab, `back` with Shift: is the browser's focus on `name` then?
    fn tab_to(p: &Page, back: bool, name: &str) -> Outcome {
        p.keys(if back { &[SHIFT, TAB] } else { &[TAB] })?;
        p.rest()?;
        let (key, at) = (if back { "Shift+Tab" } else { "Tab" }, p.active()?);
        need(at == name, || format!("{key} went to {at:?} instead of {name:?}"))
    }

    fn tab_leaves(p: &Page) -> Outcome {
        p.focus("Last")?;
        tab_to(p, false, "Page after")?;
        // From the page, Safari's Tab goes to text fields only, unless the user wants it otherwise. In the app it is egui's.
        let safari = p.driver.browser == Browser::Safari;
        if !safari {
            tab_to(p, true, "Last")?;
        }
        tab_to(p, true, "Commands")?;
        p.focus("Save")?;
        tab_to(p, true, "Page before")?;
        if safari {
            tab_to(p, false, "Commands")?;
            p.focus("Save")?;
        } else {
            tab_to(p, false, "Save")?;
        }
        // Shift isn't stuck, and the ends are no stops.
        tab_to(p, false, "Wi-Fi")?;
        need(p.js("return D.querySelectorAll('span[tabindex]').length")? == 0, || "an end can still have the focus".into())?;
        no_stray(p)
    }

    fn tab_two_apps(p: &Page) -> Outcome {
        // Its Tab only stops at text fields of a page, unless the user wants it otherwise.
        need(p.driver.browser != Browser::Safari, || LEFT_OUT.into())?;
        let app = || p.js("return [...D.querySelectorAll('[data-egui-accesskit]')].findIndex(e => e.contains(D.activeElement))");
        p.focus("Last")?;
        tab_to(p, false, "Save")?;
        need(app()? == 1, || "it isn't in the second app".into())?;
        tab_to(p, true, "Last")?;
        need(app()? == 0, || "it isn't in the first app again".into())
    }

    fn tab_kept(p: &Page) -> Outcome {
        p.focus("Last")?;
        tab_to(p, false, "Save")?;
        tab_to(p, true, "Last")
    }

    fn no_stray(p: &Page) -> Outcome {
        let stray: Vec<String> = p
            .tree()?
            .iter()
            .filter(|n| n.prop("focusable").as_deref() == Some("true") && n.name.is_empty() && n.role != "RootWebArea")
            .map(|n| n.role.clone())
            .collect();
        need(stray.is_empty(), || format!("{stray:?}"))
    }

    fn select_closed(p: &Page) -> Outcome {
        let s = p.node("combobox", "Fruit")?;
        let has = (s.value.as_str(), s.prop("expanded"), s.prop("hasPopup"));
        need(has == ("Banana", Some("false".into()), Some("listbox".into())), || format!("value, expanded, hasPopup: {has:?}"))
    }

    fn select_keys(p: &Page) -> Outcome {
        p.focus("Fruit")?;
        p.keys(&[ENTER])?;
        p.rest()?;
        need(p.js("return !!D.querySelector('[data-egui-accesskit] [role=listbox][aria-label=Fruit]')")? == true, || "it didn't open".into())?;
        p.keys(&[DOWN])?;
        p.rest()?;
        p.keys(&[ENTER])?;
        p.until("Cherry chosen", |s| s["choice"] == 3)?;
        p.rest()?;
        need(p.active()? == "Fruit", || format!("the focus is on {:?}", p.active().unwrap_or_default()))
    }

    fn select_selected(p: &Page) -> Outcome {
        p.js("D.querySelector('[data-egui-accesskit] [role=combobox]').click()")?;
        p.rest()?;
        let selected = p.node("option", "Banana")?.prop("selected");
        let other = p.node("option", "Apple")?.prop("selected");
        need((selected.as_deref(), other.as_deref()) == (Some("true"), Some("false")), || format!("Banana {selected:?}, Apple {other:?}"))
    }

    /// What the page wrote down (`&record`).
    fn recorded(p: &Page, what: &str) -> String {
        format!("{what}. Recorded: {}", p.js("return window.typed.slice(0, 80).join('; ')").unwrap_or_default())
    }

    fn search_types(p: &Page) -> Outcome {
        p.focus("Commands")?;
        p.type_text("grape 12")?;
        p.until("the text", |s| s["text"] == "grape 12")?;
        p.rest()?;
        need(p.active()? == "Commands", || format!("the focus went to {:?}", p.active().unwrap_or_default()))?;
        need(p.js("return !!D.querySelector('[data-egui-accesskit] [role=option][aria-label=\"Grape 124\"]')")? == true, || "Grape 124 isn't there".into())
    }

    /// The name of the option the focused element points at.
    fn pointed_at(p: &Page) -> Result<String, String> {
        let name = p.js("const id = D.activeElement.getAttribute('aria-activedescendant'); const e = id && D.getElementById(id); return e ? e.getAttribute('aria-label') : ''")?;
        Ok(name.as_str().unwrap_or_default().to_owned())
    }

    fn types_fast(p: &Page) -> Outcome {
        const TEXT: &str = "grape 12, mango 5 and a pear";
        p.focus("Commands")?;
        let actions = TEXT.chars().flat_map(|c| ["keyDown", "keyUp"].map(|kind| json!({"type": kind, "value": c.to_string()})));
        p.key_actions(actions.collect())?;
        p.until("the text", |s| s["text"] == TEXT).map_err(|e| recorded(p, &e))
    }

    fn search_arrows(p: &Page) -> Outcome {
        p.focus("Commands")?;
        p.rest()?;
        need(pointed_at(p)? == "Apple 0", || format!("at first {:?}, the focus on {:?}", pointed_at(p).unwrap_or_default(), p.active().unwrap_or_default()))?;
        p.keys(&[DOWN])?;
        p.until("the second option", |s| s["active"] == 1)?;
        p.keys(&[DOWN])?;
        p.until("the third", |s| s["active"] == 2)?;
        p.rest()?;
        need(p.active()? == "Commands", || format!("the focus went to {:?}", p.active().unwrap_or_default()))?;
        need(pointed_at(p)? == "Banana 2", || format!("it points at {:?}", pointed_at(p).unwrap_or_default()))
    }

    fn search_places(p: &Page) -> Outcome {
        let place = p.js("const e = D.querySelector('[data-egui-accesskit] [role=option][aria-label=\"Apricot 1\"]'); return [e.getAttribute('aria-posinset'), e.getAttribute('aria-setsize')]")?;
        need(place == json!(["2", "10000"]), || format!("position and size: {place}"))
    }

    fn search_enter(p: &Page) -> Outcome {
        p.focus("Commands")?;
        p.type_text("mango 5")?;
        p.until("the text", |s| s["text"] == "mango 5")?;
        p.rest()?;
        p.keys(&[ENTER])?;
        p.until("the first match", |s| s["chosen"] == 5)
    }

    fn search_ime(p: &Page) -> Outcome {
        p.focus("Commands")?;
        for part in ["に", "にほ", "にほん"] {
            let end = part.chars().count();
            p.cdp("Input.imeSetComposition", json!({"text": part, "selectionStart": end, "selectionEnd": end}))?;
            p.rest()?;
        }
        p.cdp("Input.insertText", json!({"text": "日本"}))?;
        p.until("日本", |s| s["text"] == "日本")
    }

    /// The live regions a screen reader listens to: their text, unless they are inert or hidden.
    const HEARD: &str = "return [...D.querySelectorAll('[aria-live]')].filter(e => !e.closest('[inert], [aria-hidden=true]')).map(e => e.textContent).join('')";

    fn heard(p: &Page, what: &str) -> Outcome {
        let mut last = Value::Null;
        for _ in 0..60 {
            last = p.js(HEARD)?;
            if last.as_str().is_some_and(|t| t.contains(what)) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let named = p.js("return [...D.querySelectorAll('[aria-live]')].map(e => (e.closest('[inert]') ? 'inert ' : '') + 'name=' + e.getAttribute('aria-label') + ' text=' + e.textContent)")?;
        Err(format!("the text of the live regions: {last}; all of them now: {named}"))
    }

    fn live(p: &Page) -> Outcome {
        p.focus("Commands")?;
        p.type_text("grape 12")?;
        p.until("the text", |s| s["text"] == "grape 12")?;
        heard(p, "options available")
    }

    fn open_dialog(p: &Page) -> Outcome {
        p.focus("Rename")?;
        p.keys(&[ENTER])?;
        p.until("the dialog", |s| s["dialog"] == true)?;
        p.rest()
    }

    fn dialog_opens(p: &Page) -> Outcome {
        open_dialog(p)?;
        let d = p.node("dialog", "Rename file")?;
        need(d.prop("modal").as_deref() == Some("true"), || "not modal".into())?;
        need(d.description == "The old name is lost.", || format!("its description: {:?}", d.description))?;
        need(p.node("button", "Save").is_err(), || "the page behind it is still there".into())?;
        let inside = p.js("return !!D.activeElement.closest('[role=dialog]')")?;
        need(inside == true, || format!("the focus is on {:?}", p.active().unwrap_or_default()))
    }

    fn dialog_keys(p: &Page) -> Outcome {
        open_dialog(p)?;
        for _ in 0..5 {
            p.keys(&[TAB])?;
            p.rest()?;
            let at = p.active()?;
            need(["Do it", "Close", "Rename file"].contains(&at.as_str()), || format!("Tab left it for {at:?}"))?;
        }
        p.keys(&[ESCAPE])?;
        p.until("the dialog closed", |s| s["dialog"] == false)?;
        p.rest()?;
        need(p.active()? == "Rename", || format!("then the focus is on {:?}", p.active().unwrap_or_default()))
    }

    fn dialog_live(p: &Page) -> Outcome {
        open_dialog(p)?;
        p.js("D.querySelector('[data-egui-accesskit] [aria-label=\"Do it\"]').click()")?;
        p.until("the press", |s| s["renamed"] == 1)?;
        heard(p, "Renamed.")
    }

    /// Is Save where egui drew it?
    fn placed(p: &Page, when: &str) -> Outcome {
        let of = |v: &Value| -> Vec<f64> { v.as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
        let at = of(&p.js("const c = D.querySelector('canvas').getBoundingClientRect(); const e = D.querySelector('[data-egui-accesskit] [aria-label=\"Save\"]').getBoundingClientRect(); return [e.x - c.x, e.y - c.y, e.width, e.height]")?);
        let drawn = of(&p.state()?["save"]);
        need(at.len() == 4 && at.iter().zip(&drawn).all(|(a, d)| (a - d).abs() < 1.0), || format!("{when}: {at:?}, drawn at {drawn:?}"))
    }

    fn places(p: &Page) -> Outcome {
        // Firefox's window becomes smaller with it.
        let large = if p.driver.browser == Browser::Firefox { 1.25 } else { 2.0 };
        for (scale, scrolled) in [(1.0, 0), (1.0, 25), (large, 0), (large, 25)] {
            if p.driver.browser == Browser::Firefox {
                p.driver.inside(&format!("Services.prefs.setStringPref('{SCALE}', '{scale}')"))?;
            } else {
                p.cdp("Emulation.setDeviceMetricsOverride", json!({"width": 1000, "height": 800, "deviceScaleFactor": scale, "mobile": false}))?;
            }
            p.js(&format!("window.scrollTo(0, {scrolled})"))?;
            std::thread::sleep(Duration::from_millis(300));
            p.nudge()?;
            placed(p, &format!("scale {scale}, scrolled {scrolled}"))?;
        }
        Ok(())
    }

    fn cost(driver: &Driver, site: &str, mode: &str, buttons: usize) -> Result<String, String> {
        let p = Page::open(driver, &format!("{site}?{mode}&buttons={buttons}"))?;
        let mut all = Vec::new();
        for _ in 0..15 {
            p.nudge()?;
            all.push(p.state()?["update_ms"].as_f64().unwrap_or(f64::NAN));
        }
        all.sort_by(f64::total_cmp);
        let update = all[all.len() / 2];
        let elements = p.js("return D.querySelectorAll('[data-accesskit-id]').length")?;
        let s = p.state()?;
        Ok(format!("| {buttons} | {mode} | {} | {elements} | {:.1} | {update:.2} |", s["nodes"], s["first_ms"].as_f64().unwrap_or(f64::NAN)))
    }

    /// Everything changes in each frame.
    fn changing(driver: &Driver, site: &str, mode: &str) -> Result<String, String> {
        let p = Page::open(driver, &format!("{site}?{mode}&scene=hazards"))?;
        p.click("Change all")?;
        p.rest()?;
        let mut all = Vec::new();
        for _ in 0..15 {
            p.nudge()?;
            all.push(p.state()?["update_ms"].as_f64().unwrap_or(f64::NAN));
        }
        all.sort_by(f64::total_cmp);
        Ok(format!("| {mode} | {:.2} |", all[all.len() / 2]))
    }

    // What can go wrong around the components.

    fn password(p: &Page) -> Outcome {
        let field = "D.querySelector('[data-egui-accesskit] input[type=password]')";
        p.js(&format!("{field}.focus()"))?;
        p.rest()?;
        p.type_text("s3cret")?;
        p.until("the password", |s| s["secret"] == "s3cret")?;
        p.keys(&[BACKSPACE])?;
        p.until("one letter less", |s| s["secret"] == "s3cre")?;
        p.rest()?;
        need(p.js(&format!("return {field} === D.activeElement"))? == true, || "the focus left it".into())?;
        let told: Vec<String> = p.tree()?.into_iter().filter(|n| n.name.contains("s3c") || n.value.contains("s3c")).map(|n| n.role).collect();
        need(told.is_empty(), || format!("read out by {told:?}"))
    }

    fn vanish(p: &Page) -> Outcome {
        p.focus("Vanish")?;
        p.keys(&[ENTER])?;
        p.until("it gone", |s| s["vanished"] == true)?;
        p.rest()?;
        let at = p.active()?;
        need(at != "<body>", || "the focus is lost to the page".into())?;
        p.keys(&[TAB])?;
        p.rest()?;
        let then = p.active()?;
        need(["Before", "Flee", "After"].contains(&then.as_str()), || format!("the focus was on {at:?}, and Tab went to {then:?}"))
    }

    fn flee(p: &Page) -> Outcome {
        p.focus("Flee")?;
        p.keys(&[ENTER])?;
        p.until("it gone", |s| s["fled"] == true)?;
        p.rest()?;
        need(p.state()?["after"] == 0, || "the key pressed the next one".into())?;
        p.focus("After")?;
        p.keys(&[ENTER])?;
        p.until("a press of the next one", |s| s["after"] == 1)
    }

    fn blur(p: &Page) -> Outcome {
        p.focus("Save")?;
        p.key_actions(json!([{"type": "keyDown", "value": ENTER}]))?;
        std::thread::sleep(Duration::from_millis(100));
        p.js("window.dispatchEvent(new Event('blur'))")?;
        std::thread::sleep(Duration::from_millis(100));
        p.key_actions(json!([{"type": "keyUp", "value": ENTER}]))?;
        p.rest()?;
        need(p.state()?["saves"] == 0, || "it was pressed".into())?;
        p.keys(&[ENTER])?;
        p.until("a press after that", |s| s["saves"] == 1)
    }

    fn two_apps(p: &Page) -> Outcome {
        let second = |what: &str| {
            let state = p.js("return window.lab2")?;
            let state: Value = serde_json::from_str(state.as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
            Ok::<Value, String>(state[what].clone())
        };
        let focus = |app: usize, name: &str| {
            p.js(&format!("D.querySelectorAll('[data-egui-accesskit]')[{app}].querySelector('[aria-label=\"{name}\"]').focus()"))?;
            p.rest()
        };
        let app = || p.js("return [...D.querySelectorAll('[data-egui-accesskit]')].findIndex(e => e.contains(D.activeElement))");
        focus(1, "Save")?;
        p.keys(&[ENTER])?;
        p.rest()?;
        need(p.state()?["saves"] == 0 && second("saves")? == 1, || "the wrong one was pressed".into())?;
        focus(1, "Commands")?;
        p.keys(&[DOWN])?;
        p.rest()?;
        need(second("active")? == 1 && p.state()?["active"] == 0, || "Down moved the wrong option".into())?;
        need(app()? == 1 && pointed_at(p)? == "Apricot 1", || format!("the field points at {:?}", pointed_at(p).unwrap_or_default()))?;
        focus(0, "Commands")?;
        need(app()? == 0 && pointed_at(p)? == "Apple 0", || format!("the first app's field points at {:?}", pointed_at(p).unwrap_or_default()))?;
        focus(1, "Commands")?;
        p.type_text("grape 12")?;
        p.rest()?;
        std::thread::sleep(Duration::from_millis(500));
        let said = p.js("return [...D.querySelectorAll('[data-egui-accesskit]')].map(e => e.nextElementSibling.textContent)")?;
        need(said[0] == "" && said[1].as_str().is_some_and(|s| s.contains("options available")), || format!("the apps said {said}"))?;
        // Side by side, not one over the other.
        let tops = p.js("return [...D.querySelectorAll('[data-egui-accesskit] [aria-label=\"Save\"]')].map(e => Math.round(e.getBoundingClientRect().y))")?;
        need(tops[1].as_i64() > tops[0].as_i64().map(|y| y + 600), || format!("they lie at {tops}"))
    }

    fn hidden(p: &Page) -> Outcome {
        p.js("document.getElementById('host').style.display = ''")?;
        std::thread::sleep(Duration::from_millis(300));
        p.nudge()?;
        placed(p, "shown")?;
        p.focus("Save")?;
        p.keys(&[ENTER])?;
        p.until("a press", |s| s["saves"] == 1)
    }

    fn shadow(p: &Page) -> Outcome {
        placed(p, "in the shadow root")?;
        p.keys(&[TAB])?;
        p.rest()?;
        need(p.active()? == "Save", || format!("Tab went to {:?}", p.active().unwrap_or_default()))?;
        search_arrows(p)
    }

    fn stays(p: &Page) -> Outcome {
        p.js("window.dispatchEvent(new Event('beforeunload'))")?;
        std::thread::sleep(Duration::from_millis(100));
        p.focus("Save")?;
        p.keys(&[ENTER])?;
        p.until("a press", |s| s["saves"] == 1)
    }

    fn no_tree(p: &Page) -> Outcome {
        need(p.js("return window.errors.length")? == 0, || "it complains before".into())?;
        p.click("Break")?;
        p.nudge()?;
        p.nudge()?;
        let said = p.js("return window.errors.filter(e => e.includes('AccessKit'))")?;
        need(said.as_array().is_some_and(|s| s.len() == 1), || format!("the console: {said}"))
    }

    fn finger(p: &Page) -> Outcome {
        let touch = |kind: &str, at: Option<(f64, f64)>| {
            if p.driver.browser == Browser::Firefox {
                let to = at.map(|(x, y)| json!({"type": "pointerMove", "duration": 0, "x": x as i64, "y": y as i64}));
                let then = match kind {
                    "touchStart" => Some(json!({"type": "pointerDown", "button": 0})),
                    "touchEnd" => Some(json!({"type": "pointerUp", "button": 0})),
                    _ => None,
                };
                let actions: Vec<Value> = to.into_iter().chain(then).collect();
                let finger = json!({"type": "pointer", "id": "finger", "parameters": {"pointerType": "touch"}, "actions": actions});
                p.driver.post("actions", json!({"actions": [finger]}))?;
            } else {
                let points: Vec<Value> = at.iter().map(|(x, y)| json!({"x": x, "y": y})).collect();
                p.cdp("Input.dispatchTouchEvent", json!({"type": kind, "touchPoints": points}))?;
            }
            std::thread::sleep(Duration::from_millis(30));
            Ok::<(), String>(())
        };
        // How far the page goes.
        let swipe = || {
            let (x, y) = p.middle("Button 5")?;
            touch("touchStart", Some((x, y)))?;
            for i in 1..=8 {
                touch("touchMove", Some((x, y - 10.0 * f64::from(i))))?;
            }
            // It rests before it is lifted: the page doesn't go on by itself.
            std::thread::sleep(Duration::from_millis(300));
            touch("touchEnd", None)?;
            p.rest()?;
            Ok::<f64, String>(y - p.middle("Button 5")?.1)
        };
        let coarse = p.js("return matchMedia('(pointer: coarse)').matches")?;
        need(coarse == true, || format!("the browser says of a coarse pointer: {coarse}"))?;
        let first = swipe()?;
        if first < 40.0 {
            return Err(format!("the page went by {first}, with the second swipe by {}", swipe()?));
        }
        let (x, after) = p.middle("Button 5")?;
        need(p.state()?["saves"] == 0, || "the button under the finger was pressed".into())?;
        touch("touchStart", Some((x, after)))?;
        touch("touchEnd", None)?;
        p.until("a press", |s| s["saves"] == 1)
    }

    fn page_stays(p: &Page) -> Outcome {
        // In view, below the middle.
        let (x, y) = p.middle("Button 14")?;
        let mouse = json!([{"type": "pointerMove", "duration": 0, "x": x as i64, "y": y as i64}, {"type": "pointerDown", "button": 0},
            {"type": "pause", "duration": 200}, {"type": "pointerUp", "button": 0}]);
        p.driver.post("actions", json!({"actions": [{"type": "pointer", "id": "mouse", "actions": mouse}]}))?;
        p.until("a press", |s| s["saves"] == 1)?;
        p.rest()?;
        let stays = |after: &str| {
            let now = p.middle("Button 14")?.1;
            need((now - y).abs() < 1.0, || format!("{after} the page went from {y} to {now}"))
        };
        stays("by the click")?;
        p.keys(&[TAB])?;
        p.rest()?;
        need(p.active()? == "Button 15", || format!("Tab went to {:?}", p.active().unwrap_or_default()))?;
        stays("by Tab")
    }

    fn errors(p: &Page) -> Outcome {
        let is = p.js("const c = document.createElement('canvas'), d = document.createElement('canvas'); d.id = 'x'; const at = document.createElement('p'); at.append(d); document.body.append(at); const said = window.labModule.install_errors(c, d); return [said, at.innerHTML]")?;
        let want = json!(["Err(CanvasNotInPage) Ok(()) Err(AlreadyInstalled) Ok(())", "<canvas id=\"x\"></canvas>"]);
        need(is == want, || format!("{is}"))
    }

    // The browser.

    const LEFT_OUT: &str = "left out";
    /// Firefox's setting for how many pixels a point has.
    const SCALE: &str = "layout.css.devPixelsPerPx";
    const TAB: &str = "\u{e004}";
    const ENTER: &str = "\u{e007}";
    const BACKSPACE: &str = "\u{e003}";
    const SHIFT: &str = "\u{e008}";
    const ESCAPE: &str = "\u{e00c}";
    const DOWN: &str = "\u{e015}";

    /// A node of the browser's accessibility tree.
    struct AxNode {
        role: String,
        name: String,
        value: String,
        description: String,
        props: Vec<(String, String)>,
    }

    impl AxNode {
        fn prop(&self, name: &str) -> Option<String> {
            self.props.iter().find(|p| p.0 == name).map(|p| p.1.clone())
        }
    }

    pub fn text(v: &Value) -> String {
        match &v["value"] {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        }
    }

    pub struct Page<'a> {
        driver: &'a Driver,
    }

    impl<'a> Page<'a> {
        pub fn open(driver: &'a Driver, url: &str) -> Result<Self, String> {
            let page = Self { driver };
            let phone = url.contains("&touch");
            match driver.browser {
                Browser::Chrome => page.emulate(phone)?,
                Browser::Firefox => driver.set_phone(phone)?,
                // It has no fingers on a Mac.
                Browser::Safari if phone => return Err(LEFT_OUT.into()),
                Browser::Safari => {}
            }
            driver.post("url", json!({ "url": url }))?;
            if url.contains("page=hidden") {
                // Nothing is drawn yet.
                std::thread::sleep(Duration::from_millis(1500));
                return Ok(page);
            }
            for _ in 0..200 {
                if page.js("return !!window.lab && !!D.querySelector('[data-accesskit-id]')")? == true {
                    let rests = page.rest();
                    // Some pages of the gallery always move.
                    if !url.contains("scene=gallery") {
                        rests?;
                    }
                    return Ok(page);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(format!("the app didn't start: {}", page.js("return String(window.labError)")?))
        }

        /// The window as it is, or as that of a phone.
        fn emulate(&self, phone: bool) -> Outcome {
            self.cdp("Emulation.clearDeviceMetricsOverride", json!({}))?;
            if phone {
                self.cdp("Emulation.setDeviceMetricsOverride", json!({"width": 1000, "height": 800, "deviceScaleFactor": 1, "mobile": true}))?;
            }
            self.cdp("Emulation.setTouchEmulationEnabled", json!({"enabled": phone, "maxTouchPoints": 5})).map(drop)
        }

        pub fn js(&self, script: &str) -> Result<Value, String> {
            self.driver.post("execute/sync", json!({"script": format!("const D = window.labRoot || document; {script}"), "args": []}))
        }

        /// Chrome's own protocol.
        pub fn cdp(&self, cmd: &str, params: Value) -> Result<Value, String> {
            if self.driver.browser != Browser::Chrome {
                return Err(LEFT_OUT.into());
            }
            self.driver.post("goog/cdp/execute", json!({"cmd": cmd, "params": params}))
        }

        /// What the app itself says.
        fn state(&self) -> Result<Value, String> {
            let json = self.js("return window.lab")?;
            serde_json::from_str(json.as_str().unwrap_or_default()).map_err(|e| e.to_string())
        }

        fn until(&self, what: &str, there: impl Fn(&Value) -> bool) -> Outcome {
            let mut last = Value::Null;
            for _ in 0..60 {
                last = self.state()?;
                if there(&last) {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(format!("no {what}. The app: {last}; the browser's focus: {:?}", self.active()?))
        }

        /// Move the pointer over nothing: a frame is drawn, and nothing in the tree is another.
        fn nudge(&self) -> Outcome {
            let before = self.state()?["frames"].clone();
            self.driver.post(
                "actions",
                json!({"actions": [{"type": "pointer", "id": "mouse", "actions": [
                    {"type": "pointerMove", "duration": 0, "x": 700, "y": 500}, {"type": "pointerMove", "duration": 0, "x": 710, "y": 510}
                ]}]}),
            )?;
            self.until("frame after the pointer moved", |s| s["frames"] != before)?;
            self.rest()
        }

        /// Until the app hasn't drawn for a while.
        pub fn rest(&self) -> Outcome {
            let mut last = Value::Null;
            for _ in 0..60 {
                std::thread::sleep(Duration::from_millis(120));
                let frames = self.state()?["frames"].clone();
                if frames == last {
                    return Ok(());
                }
                last = frames;
            }
            Err("it never stops repainting".into())
        }

        /// Put the browser's focus on a control, as a screen reader does.
        fn focus(&self, name: &str) -> Outcome {
            self.js(&format!("D.querySelector('[data-egui-accesskit] [aria-label=\"{name}\"]').focus()"))?;
            self.rest()?;
            let at = self.active()?;
            need(at == name, || format!("focusing {name:?} put the focus on {at:?}"))
        }

        /// Where the element of a control is, in the window.
        fn middle(&self, name: &str) -> Result<(f64, f64), String> {
            let at = self.js(&format!(
                "const r = D.querySelector('[data-egui-accesskit] [aria-label=\"{name}\"]').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]"
            ))?;
            at[0].as_f64().zip(at[1].as_f64()).ok_or_else(|| format!("{name:?} is at {at}"))
        }

        /// The name of what has the browser's focus.
        fn active(&self) -> Result<String, String> {
            let name = self.js("const e = D.activeElement; return e.getAttribute('aria-label') || '<' + e.tagName.toLowerCase() + '>'")?;
            Ok(name.as_str().unwrap_or_default().to_owned())
        }

        /// Press the keys together, then let them go.
        fn keys(&self, keys: &[&str]) -> Outcome {
            let down = keys.iter().map(|k| json!({"type": "keyDown", "value": k}));
            let up = keys.iter().rev().map(|k| json!({"type": "keyUp", "value": k}));
            // Long enough for a frame in between.
            let actions: Vec<Value> = down.chain([json!({"type": "pause", "duration": 40})]).chain(up).collect();
            self.key_actions(json!(actions))
        }

        fn key_actions(&self, actions: Value) -> Outcome {
            self.driver.post("actions", json!({"actions": [{"type": "key", "id": "keyboard", "actions": actions}]})).map(drop)
        }

        /// As a screen reader does it.
        fn click(&self, name: &str) -> Outcome {
            self.js(&format!("D.querySelector('[data-egui-accesskit] [aria-label=\"{name}\"]').click()"))?;
            self.rest()
        }

        fn type_text(&self, text: &str) -> Outcome {
            text.chars().try_for_each(|c| self.keys(&[&c.to_string()]))
        }

        /// The browser's accessibility tree, without what it ignores.
        fn tree(&self) -> Result<Vec<AxNode>, String> {
            if self.driver.browser == Browser::Firefox {
                // It is told of changes a little later: until it stays the same.
                let mut tree = Value::Null;
                for _ in 0..12 {
                    std::thread::sleep(Duration::from_millis(400));
                    let now = self.driver.inside(include_str!("firefox_tree.js"))?;
                    if now == tree {
                        break;
                    }
                    tree = now;
                }
                let word = |v: &Value| v.as_str().unwrap_or_default().to_owned();
                let node = |n: &Value| AxNode {
                    role: word(&n["role"]),
                    name: word(&n["name"]),
                    value: word(&n["value"]),
                    description: word(&n["description"]),
                    props: n["props"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), word(v))).collect(),
                };
                return Ok(tree.as_array().into_iter().flatten().map(node).collect());
            }
            let tree = self.cdp("Accessibility.getFullAXTree", json!({}))?;
            let nodes = tree["nodes"].as_array().ok_or("no accessibility tree")?;
            let props = |n: &Value| {
                n["properties"].as_array().into_iter().flatten().map(|p| (p["name"].as_str().unwrap_or_default().to_owned(), text(&p["value"]))).collect()
            };
            let node = |n: &Value| AxNode {
                role: text(&n["role"]),
                name: text(&n["name"]),
                value: text(&n["value"]),
                description: text(&n["description"]),
                props: props(n),
            };
            Ok(nodes.iter().filter(|n| n["ignored"] != true).map(node).collect())
        }

        fn all(&self, role: &str, name: &str) -> Vec<AxNode> {
            self.tree().unwrap_or_default().into_iter().filter(|n| n.role == role && n.name == name).collect()
        }

        fn node(&self, role: &str, name: &str) -> Result<AxNode, String> {
            if self.driver.browser == Browser::Safari {
                return Err(LEFT_OUT.into());
            }
            let mut found = self.all(role, name);
            if self.driver.browser == Browser::Firefox && found.is_empty() {
                // The same twice, but of before.
                std::thread::sleep(Duration::from_secs(1));
                found = self.all(role, name);
            }
            match found.len() {
                1 => Ok(found.remove(0)),
                n => {
                    let roles: Vec<String> = self.tree()?.into_iter().filter(|n| n.name == name).map(|n| n.role).collect();
                    Err(format!("{n} nodes {role} {name:?}; with that name there are {roles:?}"))
                }
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Browser {
        Chrome,
        Firefox,
        Safari,
    }

    /// The browser's driver and its session, over WebDriver's JSON.
    pub struct Driver {
        child: Child,
        port: u16,
        session: String,
        browser: Browser,
    }

    impl Driver {
        fn start(browser: Browser) -> Result<Self, String> {
            let (dir, name) = match browser {
                Browser::Chrome => ("CHROMEWEBDRIVER", "chromedriver"),
                Browser::Firefox => ("GECKOWEBDRIVER", "geckodriver"),
                Browser::Safari => ("SAFARIWEBDRIVER", "safaridriver"),
            };
            let program = std::env::var(dir).map_or_else(|_| name.into(), |dir| format!("{dir}/{name}"));
            let port = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| e.to_string())?.port();
            let mut command = Command::new(&program);
            match browser {
                Browser::Safari => command.args(["-p", &port.to_string()]),
                _ => command.arg(format!("--port={port}")),
            };
            if browser == Browser::Firefox {
                // For `inside`.
                command.arg("--allow-system-access").stderr(Stdio::null());
            }
            let child = command.stdout(Stdio::null()).spawn().map_err(|e| format!("{program}: {e}"))?;
            let mut driver = Self { child, port, session: String::new(), browser };
            let began = Instant::now();
            while TcpStream::connect(("127.0.0.1", port)).is_err() {
                if began.elapsed() > Duration::from_secs(20) {
                    return Err(format!("{name} doesn't answer"));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            // It only opens the page of this program. WebGL without a graphics card.
            let args = ["--headless=new", "--no-sandbox", "--enable-unsafe-swiftshader", "--window-size=1000,800"];
            let chrome = json!({"browserName": "chrome", "goog:chromeOptions": {"args": args}});
            let prefs = json!({"webgl.force-enabled": true, "dom.w3c_touch_events.enabled": 1});
            let gecko = json!({"browserName": "firefox", "moz:firefoxOptions": {"args": ["--width=1000", "--height=885"], "prefs": prefs}});
            let wanted = match browser {
                Browser::Chrome => chrome,
                Browser::Firefox => gecko,
                Browser::Safari => json!({"browserName": "safari"}),
            };
            let made = driver.request("POST", "/session", &json!({"capabilities": {"alwaysMatch": wanted}}))?;
            driver.session = made["sessionId"].as_str().ok_or("no session")?.to_owned();
            println!("{browser:?} {}\n", made["capabilities"]["browserVersion"].as_str().unwrap_or("?"));
            Ok(driver)
        }

        /// Firefox says that a finger is the main way to point (1), or what the system says. At its usual scale.
        fn set_phone(&self, phone: bool) -> Outcome {
            let pointer = "ui.primaryPointerCapabilities";
            let set = if phone { format!("Services.prefs.setIntPref('{pointer}', 1)") } else { format!("Services.prefs.clearUserPref('{pointer}')") };
            self.inside(&format!("{set}; Services.prefs.clearUserPref('{SCALE}')")).map(drop)
        }

        /// Run a script in Firefox itself, not in the page.
        fn inside(&self, script: &str) -> Result<Value, String> {
            self.post("moz/context", json!({"context": "chrome"}))?;
            let done = self.post("execute/sync", json!({"script": script, "args": []}));
            self.post("moz/context", json!({"context": "content"}))?;
            done
        }

        fn post(&self, what: &str, body: Value) -> Result<Value, String> {
            self.request("POST", &format!("/session/{}/{what}", self.session), &body)
        }

        fn request(&self, method: &str, path: &str, body: &Value) -> Result<Value, String> {
            let body = body.to_string();
            let io = |e: std::io::Error| format!("chromedriver: {e}");
            let mut s = TcpStream::connect(("127.0.0.1", self.port)).map_err(io)?;
            s.set_read_timeout(Some(Duration::from_secs(60))).map_err(io)?;
            write!(
                s,
                "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                self.port,
                body.len()
            )
            .map_err(io)?;
            let answer = read_message(&mut s).map_err(io)?;
            let mut answer: Value = serde_json::from_slice(&answer).map_err(|e| format!("chromedriver: {e}"))?;
            let value = answer["value"].take();
            match value["error"].as_str() {
                Some(e) => Err(format!("{e}: {}", value["message"].as_str().unwrap_or_default().lines().next().unwrap_or_default())),
                None => Ok(value),
            }
        }
    }

    impl Drop for Driver {
        fn drop(&mut self) {
            if !self.session.is_empty() {
                drop(self.request("DELETE", &format!("/session/{}", self.session), &json!({})));
            }
            drop(self.child.kill());
            drop(self.child.wait());
        }
    }

    /// The body of an HTTP message with a length.
    fn read_message(s: &mut TcpStream) -> std::io::Result<Vec<u8>> {
        let (mut all, mut part) = (Vec::new(), [0; 16384]);
        loop {
            let n = s.read(&mut part)?;
            all.extend_from_slice(&part[..n]);
            let Some(head) = all.windows(4).position(|w| w == b"\r\n\r\n") else {
                if n == 0 {
                    return Ok(all);
                }
                continue;
            };
            let headers = String::from_utf8_lossy(&all[..head]).to_ascii_lowercase();
            let length = headers.lines().find_map(|l| l.strip_prefix("content-length:")?.trim().parse::<usize>().ok());
            if n == 0 || length.is_some_and(|l| all.len() >= head + 4 + l) {
                return Ok(all.split_off(head + 4));
            }
        }
    }

    /// Serve the page to this computer only. Its address.
    fn serve(dir: &str) -> Result<String, String> {
        let read = |name: &str| std::fs::read(format!("{dir}/{name}")).map_err(|e| format!("{dir}/{name}: {e}"));
        let (js, wasm) = (read("lab.js")?, read("lab_bg.wasm")?);
        println!("The page's WebAssembly: {} KB", wasm.len() / 1024);
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let address = listener.local_addr().map_err(|e| e.to_string())?;
        let files = std::sync::Arc::new((js, wasm));
        std::thread::spawn(move || {
            for mut s in listener.incoming().flatten() {
                let files = files.clone();
                // Each on its own: Safari opens connections ahead that it may never use, and the others would wait for them.
                std::thread::spawn(move || {
                    let mut request = [0; 4096];
                    let n = s.read(&mut request).unwrap_or(0);
                    let line = String::from_utf8_lossy(&request[..n]).lines().next().unwrap_or_default().to_owned();
                    let (kind, body): (&str, &[u8]) = match line.split(' ').nth(1).unwrap_or("/") {
                        "/lab.js" => ("text/javascript", &files.0),
                        "/lab_bg.wasm" => ("application/wasm", &files.1),
                        _ => ("text/html", include_bytes!("../index.html")),
                    };
                    let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    drop(s.write_all(head.as_bytes()).and_then(|()| s.write_all(body)));
                });
            }
        });
        Ok(format!("http://{address}/"))
    }
}
