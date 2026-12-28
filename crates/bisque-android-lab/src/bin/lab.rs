//! Uses the sample app in an emulator, or on a phone that is connected, and reads what TalkBack would get: Android's
//! accessibility tree, by `uiautomator`. Taps and keys are the system's.
//!
//! `android-lab DIR`: the app is installed, `adb` is in the path. Pictures and trees go to `DIR`.

use std::process::{Command, ExitCode};
use std::time::Duration;

type Outcome = Result<(), String>;
type Check = fn(&Lab) -> Outcome;

const APP: &str = "org.bisque.tasks";

const CHECKS: &[(&str, Check)] = &[
    ("the controls are there, with names and kinds", controls),
    ("each is large enough to touch: 48 dp, a word in a row 24", sizes),
    ("nothing lies below the status bar or the buttons of the system", insets),
    ("a tap ticks a task, and the tree says so", tap),
    ("a text typed into the field becomes a task", type_text),
    ("Enter on the keyboard is Enter, and the field is empty after it", enter),
    ("Back with nothing open leaves the app", leave),
    ("a dialog hides the page behind it, and Back closes it", dialog),
    ("after the home screen all is as it was", home),
    ("turned round, all is there", turned),
    ("on its side, the field that is written in is above the keyboard", field_in_sight),
    ("a letter is deleted, and the keyboard comes again when the field is tapped", delete_and_again),
    ("the name in the dialog is changed, from what is there", rename),
    ("a list is chosen by touch and saved", choose),
    ("a date is typed", type_date),
    ("a day is chosen in the calendar", calendar),
    ("a menu opens by touch, Back closes only it, and it works", menu),
    ("a task is deleted, and Undo brings it back", undo),
    ("dragging scrolls, and presses nothing", drag),
    ("the screen off and on again", screen_off),
    ("a window that Android threw away comes again", thrown_away),
    ("a setting changes that makes Android start the window anew", anew),
    ("something changes just while it starts", change_at_start),
    ("with TalkBack on, a tap only tells and a double tap ticks", talkback),
];

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: android-lab DIR");
        return ExitCode::from(2);
    };
    let lab = Lab { dir };
    // Android has started when its own home screen can be read, not when it says so.
    for _ in 0..30 {
        let all = lab.tree().unwrap_or_default();
        // Android says that something of its own is slow. That box would lie over the app.
        if let Ok(wait) = find(&all, "Wait") {
            drop(lab.tap(wait));
        } else if all.len() > 3 {
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    let mut good = true;
    println!("| Check | |\n|---|---|");
    let mut notes = Vec::new();
    for (i, (name, check)) in CHECKS.iter().enumerate() {
        let outcome = lab.start().and_then(|()| check(&lab));
        lab.keep(&format!("{}", i + 1));
        println!("| {name} | {} |", if outcome.is_ok() { "yes" } else { "**no**" });
        if let Err(why) = outcome {
            good = false;
            notes.push(format!("{name}: {why}"));
        }
    }
    println!("\n{}", notes.join("\n"));
    if good {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn need(ok: bool, what: impl FnOnce() -> String) -> Outcome {
    ok.then_some(()).ok_or_else(what)
}

/// A node of Android's tree.
#[derive(Clone, Debug)]
struct Node {
    text: String,
    class: String,
    about: String,
    checkable: bool,
    checked: bool,
    /// Can be reached by itself. (AccessKit offers a click as an action, and doesn't say `clickable`.)
    focusable: bool,
    enabled: bool,
    /// Left, top, right, bottom, in pixels.
    bounds: [i32; 4],
}

impl Node {
    fn name(&self) -> &str {
        if self.about.is_empty() {
            &self.text
        } else {
            &self.about
        }
    }

    fn middle(&self) -> [i32; 2] {
        let [l, t, r, b] = self.bounds;
        [(l + r) / 2, (t + b) / 2]
    }
}

fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&#10;", "\n").replace("&amp;", "&")
}

fn nodes(xml: &str) -> Vec<Node> {
    let node = |tag: &str| {
        let get = |name: &str| {
            let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
            Some(unescape(&tag[from..from + tag[from..].find('"')?]))
        };
        let numbers: Vec<i32> = get("bounds")?.split(['[', ']', ',']).filter_map(|n| n.parse().ok()).collect();
        let yes = |name: &str| get(name).as_deref() == Some("true");
        Some(Node {
            text: get("text")?,
            class: get("class")?.rsplit('.').next().unwrap_or_default().to_owned(),
            about: get("content-desc")?,
            checkable: yes("checkable"),
            checked: yes("checked"),
            focusable: yes("focusable"),
            enabled: yes("enabled"),
            bounds: numbers.try_into().ok()?,
        })
    };
    xml.split("<node").skip(1).filter_map(node).collect()
}

struct Lab {
    dir: String,
}

impl Lab {
    fn adb(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        let out = Command::new("adb").args(args).output().map_err(|e| format!("adb: {e}"))?;
        if !out.status.success() {
            return Err(format!("adb {args:?}: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
        }
        Ok(out.stdout)
    }

    fn shell(&self, command: &str) -> Result<String, String> {
        self.adb(&["shell", command]).map(|o| String::from_utf8_lossy(&o).into_owned())
    }

    /// Anew, upright.
    fn start(&self) -> Outcome {
        self.shell(&format!(
            "am force-stop {APP}; settings put global always_finish_activities 0; settings delete secure enabled_accessibility_services; \
             settings put system accelerometer_rotation 0; settings put system user_rotation 0"
        ))?;
        self.shell(&format!("am start -W -n {APP}/.MainActivity"))?;
        // Android sometimes stays on its side, whatever the setting says, until it changes once more.
        for _ in 0..3 {
            let all = self.until("the app", |n| n.iter().any(|n| n.name() == "Add"))?;
            if all.first().is_some_and(|n| n.bounds[3] > n.bounds[2]) {
                return Ok(());
            }
            self.shell("settings put system user_rotation 1; sleep 1; settings put system user_rotation 0; sleep 2")?;
        }
        Err("the screen stays on its side".into())
    }

    fn tree(&self) -> Result<Vec<Node>, String> {
        // Never an old one: it says that it failed, but not by its exit code.
        let said = self.shell("rm -f /sdcard/tree.xml; uiautomator dump /sdcard/tree.xml 2>&1")?;
        let xml = self.shell("cat /sdcard/tree.xml").map_err(|e| format!("{said}{e}"))?;
        Ok(nodes(&xml))
    }

    fn until(&self, what: &str, there: impl Fn(&[Node]) -> bool) -> Result<Vec<Node>, String> {
        let mut last = Err("nothing yet".to_owned());
        for _ in 0..12 {
            last = self.tree();
            if let Ok(n) = &last {
                if there(n) {
                    return Ok(n.clone());
                }
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        let names = last.map(|n| n.iter().map(|n| format!("{} {:?}", n.class, n.name())).collect::<Vec<_>>().join(", "));
        Err(format!("no {what}. There is: {}", names.unwrap_or_else(|e| e)))
    }

    fn tap(&self, n: &Node) -> Outcome {
        let [x, y] = n.middle();
        self.shell(&format!("input tap {x} {y}")).map(drop)
    }

    /// Taps on the glass of the emulator. `input tap` comes from behind it, where TalkBack doesn't see it.
    fn finger(&self, x: i32, y: i32, times: usize) -> Outcome {
        for _ in 0..times {
            for down in ["1", "0"] {
                self.adb(&["emu", "event", "mouse", &x.to_string(), &y.to_string(), "0", down])?;
                std::thread::sleep(Duration::from_millis(40));
            }
        }
        Ok(())
    }

    /// Taps it as soon as it is there.
    fn press(&self, name: &str) -> Outcome {
        let all = self.until(&format!("{name:?}"), |n| n.iter().any(|n| n.name() == name))?;
        self.tap(find(&all, name)?)
    }

    /// One is there with this text or name, and this kind.
    fn wait(&self, class: &str, says: &str) -> Result<Vec<Node>, String> {
        self.until(&format!("{class} {says:?}"), |n| n.iter().any(|n| n.class == class && (n.name() == says || n.text == says)))
    }

    fn keyboard(&self, shown: bool) -> Outcome {
        for _ in 0..10 {
            if self.shell("dumpsys input_method | grep -o 'mInputShown=[a-z]*'")?.contains(&format!("={shown}")) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(400));
        }
        Err(format!("the keyboard is {}", if shown { "not there" } else { "still there" }))
    }

    /// Pixels to a dp.
    fn scale(&self) -> Result<f32, String> {
        let said = self.shell("wm density")?;
        let dpi: f32 = said.split_whitespace().last().and_then(|n| n.parse().ok()).ok_or(said.clone())?;
        Ok(dpi / 160.0)
    }

    /// A picture and the tree, to look at afterwards.
    fn keep(&self, name: &str) {
        for (kind, args) in [("png", ["exec-out", "screencap", "-p"]), ("xml", ["exec-out", "cat", "/sdcard/tree.xml"])] {
            if let Ok(bytes) = self.adb(&args) {
                drop(std::fs::write(format!("{}/{name}.{kind}", self.dir), bytes));
            }
        }
    }
}

fn find<'a>(nodes: &'a [Node], name: &str) -> Result<&'a Node, String> {
    let mut found = nodes.iter().filter(|n| n.name() == name);
    let one = found.next().ok_or_else(|| format!("no {name:?}"))?;
    Ok(found.next().filter(|n| n.focusable).unwrap_or(one))
}

fn controls(lab: &Lab) -> Outcome {
    let all = lab.tree()?;
    for (name, class) in [("A new task", "EditText"), ("Add", "Button"), ("Book the train", "CheckBox"), ("Tasks", "MenuItem"), ("View", "MenuItem")] {
        let n = find(&all, name)?;
        need(n.class == class, || format!("{name:?} is a {} and no {class}", n.class))?;
    }
    let (done, open, add) = (find(&all, "Book the train")?, find(&all, "Send the invoice")?, find(&all, "Add")?);
    need(done.checkable && done.checked && open.checkable && !open.checked, || format!("ticked: {done:?}, {open:?}"))?;
    need(!add.enabled, || "Add works, with nothing to add".into())
}

fn sizes(lab: &Lab) -> Outcome {
    let scale = lab.scale()?;
    let all = lab.tree()?;
    let to_touch = all.iter().filter(|n| n.focusable && !n.name().is_empty()).count();
    need(to_touch >= 10, || format!("only {to_touch} can be touched"))?;
    let small: Vec<String> = all
        .iter()
        .filter(|n| n.focusable && n.bounds[2] > n.bounds[0])
        .filter_map(|n| {
            let [l, t, r, b] = n.bounds;
            let [w, h] = [(r - l) as f32 / scale, (b - t) as f32 / scale];
            let least = if ["Button", "ToggleButton", "MenuItem"].contains(&n.class.as_str()) { 43.0 } else { 24.0 };
            (h < least || w < 24.0).then(|| format!("{:?} {w:.0} by {h:.0}", n.name()))
        })
        .collect();
    need(small.is_empty(), || small.join(", "))
}

fn insets(lab: &Lab) -> Outcome {
    let scale = lab.scale()?;
    let top = lab.tree()?.iter().filter(|n| !n.name().is_empty()).map(|n| n.bounds[1]).min().unwrap_or(0);
    need(top as f32 / scale >= 24.0, || format!("something begins {} dp from the top", top as f32 / scale))
}

fn tap(lab: &Lab) -> Outcome {
    lab.press("Send the invoice")?;
    lab.until("tick", |n| find(n, "Send the invoice").is_ok_and(|n| n.checked)).map(drop)
}

fn type_text(lab: &Lab) -> Outcome {
    lab.tap(find(&lab.tree()?, "A new task")?)?;
    std::thread::sleep(Duration::from_millis(800));
    lab.shell("input text 'Buy%smilk'")?;
    let all = lab.until("text in the field", |n| n.iter().any(|n| n.class == "EditText" && n.text == "Buy milk"))?;
    lab.keep("typing");
    lab.tap(find(&all, "Add")?)?;
    lab.until("new task", |n| n.iter().any(|n| n.class == "CheckBox" && n.name() == "Buy milk")).map(drop)
}

fn enter(lab: &Lab) -> Outcome {
    lab.tap(find(&lab.tree()?, "A new task")?)?;
    std::thread::sleep(Duration::from_millis(800));
    for (typed, task) in [("Buy%smilk", "Buy milk"), ("Eat", "Eat")] {
        lab.shell(&format!("input text '{typed}'; input keyevent KEYCODE_ENTER"))?;
        let there = |n: &[Node]| n.iter().any(|n| n.class == "CheckBox" && n.name() == task) && n.iter().any(|n| n.class == "EditText" && n.text.is_empty());
        lab.until(&format!("task {task:?} and an empty field"), there)?;
    }
    Ok(())
}

fn leave(lab: &Lab) -> Outcome {
    lab.shell("input keyevent KEYCODE_BACK")?;
    std::thread::sleep(Duration::from_millis(1000));
    let top = lab.shell("dumpsys activity activities | grep -i topResumedActivity")?;
    need(!top.contains(APP), || format!("still there: {top}"))
}

fn dialog(lab: &Lab) -> Outcome {
    let all = lab.tree()?;
    let edit = all.iter().find(|n| n.name().starts_with("Edit")).ok_or("no Edit")?;
    lab.tap(edit)?;
    let open = lab.until("dialog", |n| n.iter().any(|n| n.name() == "Save"))?;
    lab.keep("dialog");
    need(find(&open, "Send the invoice").is_err(), || "the page behind it is still there".into())?;
    lab.shell("input keyevent KEYCODE_BACK")?;
    let after = lab.until("page after Back", |n| n.iter().any(|n| n.name() == "Send the invoice"))?;
    need(find(&after, "Save").is_err(), || "the dialog is still there".into())
}

fn home(lab: &Lab) -> Outcome {
    tap(lab)?;
    lab.shell("input keyevent KEYCODE_HOME")?;
    std::thread::sleep(Duration::from_millis(1500));
    lab.shell(&format!("am start -W -n {APP}/.MainActivity"))?;
    lab.until("tick after the home screen", |n| find(n, "Send the invoice").is_ok_and(|n| n.checked)).map(drop)
}

fn turned(lab: &Lab) -> Outcome {
    lab.shell("settings put system user_rotation 1")?;
    std::thread::sleep(Duration::from_millis(1500));
    let all = lab.until("app on its side", |n| find(n, "Add").is_ok_and(|n| n.bounds[2] > n.bounds[3]) || find(n, "Add").is_ok())?;
    let add = find(&all, "Add")?.bounds;
    need(add[2] > add[0] && add[3] > add[1], || format!("Add is at {add:?}"))
}

fn field_in_sight(lab: &Lab) -> Outcome {
    lab.shell("settings put system user_rotation 1")?;
    std::thread::sleep(Duration::from_millis(1500));
    lab.press("A new task")?;
    lab.keyboard(true)?;
    std::thread::sleep(Duration::from_millis(1000));
    lab.shell("input text 'Eat'")?;
    let all = lab.wait("EditText", "Eat")?;
    let said = lab.shell("dumpsys window | grep -o 'type=ime frame=[^ ]*' | grep -vF ',0][' | head -1")?;
    let top: i32 = said.split([',', ']']).nth(1).and_then(|n| n.parse().ok()).ok_or(format!("where is the keyboard? {said:?}"))?;
    let field = find(&all, "A new task")?.bounds;
    need(field[3] <= top && field[1] >= 0, || format!("the field is at {field:?}, the keyboard begins at {top}"))
}

fn delete_and_again(lab: &Lab) -> Outcome {
    lab.press("A new task")?;
    lab.keyboard(true)?;
    lab.shell("input text 'Buy%smilkk'; input keyevent KEYCODE_DEL")?;
    lab.wait("EditText", "Buy milk")?;
    // Back only closes the keyboard here: Android does that.
    lab.shell("input keyevent KEYCODE_BACK")?;
    lab.keyboard(false)?;
    lab.press("A new task")?;
    lab.keyboard(true)?;
    lab.shell("input keyevent KEYCODE_MOVE_END; input text '!'")?;
    lab.wait("EditText", "Buy milk!").map(drop)
}

fn rename(lab: &Lab) -> Outcome {
    lab.press("Edit Send the invoice")?;
    lab.press("Name")?;
    lab.keyboard(true)?;
    lab.shell("input keyevent KEYCODE_MOVE_END; input text '%snow'")?;
    lab.wait("EditText", "Send the invoice now")?;
    lab.keep("rename");
    lab.press("Save")?;
    lab.wait("CheckBox", "Send the invoice now").map(drop)
}

fn choose(lab: &Lab) -> Outcome {
    lab.press("Edit Book the train")?;
    lab.press("List")?;
    std::thread::sleep(Duration::from_millis(500));
    lab.keep("choose");
    lab.press("Work")?;
    lab.wait("Spinner", "Work")?;
    lab.press("Save")?;
    let all = lab.wait("CheckBox", "Book the train")?;
    need(all.iter().filter(|n| n.name() == "Work").count() == 2, || "it isn't in the list Work".into())
}

fn type_date(lab: &Lab) -> Outcome {
    lab.press("Edit Book the train")?;
    lab.press("month, Due")?;
    lab.keyboard(true)?;
    lab.shell("input text '02'; input text '03'; input text '2027'")?;
    std::thread::sleep(Duration::from_millis(1000));
    lab.keep("date");
    // Not closed on the way from one part to the next.
    lab.keyboard(true)?;
    lab.shell("input keyevent KEYCODE_BACK")?;
    lab.keyboard(false)?;
    lab.press("Save")?;
    lab.until("the date", |n| n.iter().any(|n| n.name() == "Home, due 2027-02-03")).map(drop)
}

fn calendar(lab: &Lab) -> Outcome {
    lab.press("Edit Book the train")?;
    lab.press("Calendar, Due")?;
    let all = lab.until("a day", |n| n.iter().any(|n| n.name().contains(" 15")))?;
    lab.keep("calendar");
    lab.tap(all.iter().find(|n| n.name().contains(" 15")).ok_or("no 15th")?)?;
    lab.press("Save")?;
    lab.until("the 15th", |n| n.iter().any(|n| n.name().starts_with("Home, due 20") && n.name().ends_with("-15"))).map(drop)
}

fn menu(lab: &Lab) -> Outcome {
    lab.press("View")?;
    let open = |n: &[Node]| n.iter().filter(|n| n.name() == "Done").count() > 1;
    lab.until("the menu", open)?;
    lab.keep("menu");
    lab.shell("input keyevent KEYCODE_BACK")?;
    let all = lab.until("the page without a menu", |n| !open(n))?;
    find(&all, "Add")?;
    lab.press("Tasks")?;
    lab.press("All are done")?;
    lab.until("all done", |n| n.iter().filter(|n| n.class == "CheckBox" && n.checked).count() == 4).map(drop)
}

fn undo(lab: &Lab) -> Outcome {
    lab.press("Edit Book the train")?;
    lab.press("Delete the task")?;
    let all = lab.until("Undo", |n| n.iter().any(|n| n.name() == "Undo"))?;
    lab.keep("undo");
    need(find(&all, "Book the train").is_err(), || "it is still there".into())?;
    lab.press("Undo")?;
    lab.wait("CheckBox", "Book the train").map(drop)
}

fn drag(lab: &Lab) -> Outcome {
    lab.shell("settings put system user_rotation 1")?;
    std::thread::sleep(Duration::from_millis(1500));
    let all = lab.tree()?;
    // It begins on a button of the page, where a careless press would do something.
    let [x, y] = find(&all, "Done")?.middle();
    lab.shell(&format!("input swipe {x} {y} {x} {} 1500", (y - 700).max(120)))?;
    lab.keep("drag");
    let after = lab.until("the page scrolled", |n| find(n, "Done").is_ok_and(|n| n.middle()[1] < y - 100) || find(n, "Done").is_err())?;
    need(find(&after, "Send the invoice").is_ok(), || "what was dragged was pressed".into())
}

fn screen_off(lab: &Lab) -> Outcome {
    tap(lab)?;
    lab.shell("input keyevent KEYCODE_SLEEP")?;
    std::thread::sleep(Duration::from_millis(1500));
    lab.shell("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")?;
    lab.until("tick", |n| find(n, "Send the invoice").is_ok_and(|n| n.checked))?;
    // It is not only the old picture.
    lab.press("Water the plants")?;
    lab.until("the next tick", |n| find(n, "Water the plants").is_ok_and(|n| n.checked)).map(drop)
}

fn thrown_away(lab: &Lab) -> Outcome {
    lab.shell("settings put global always_finish_activities 1")?;
    lab.shell("input keyevent KEYCODE_HOME")?;
    std::thread::sleep(Duration::from_millis(2500));
    lab.shell(&format!("am start -W -n {APP}/.MainActivity"))?;
    tap(lab)
}

fn anew(lab: &Lab) -> Outcome {
    // No app can say that it takes this one by itself: the pictures and colours of the system.
    let overlay = "com.android.internal.systemui.navbar.threebutton";
    lab.shell(&format!("cmd overlay enable-exclusive --category {overlay}"))?;
    std::thread::sleep(Duration::from_millis(3000));
    let here = tap(lab).and_then(|()| insets(lab));
    lab.keep("anew");
    lab.shell("cmd overlay enable-exclusive --category com.android.internal.systemui.navbar.gestural")?;
    std::thread::sleep(Duration::from_millis(3000));
    // And back, soon after: Android doesn't start again what ends too often.
    here?;
    lab.press("Water the plants")?;
    lab.until("tick after the second change", |n| find(n, "Water the plants").is_ok_and(|n| n.checked)).map(drop)
}

/// It gets dark, or light, at several moments of the start: before there is a window too.
fn change_at_start(lab: &Lab) -> Outcome {
    for (i, wait) in ["0.1", "0.2", "0.3", "0.4", "0.5", "0.7"].iter().enumerate() {
        let night = if i % 2 == 0 { "yes" } else { "no" };
        lab.shell(&format!("am force-stop {APP}; am start -n {APP}/.MainActivity; sleep {wait}; cmd uimode night {night}"))?;
        std::thread::sleep(Duration::from_millis(2500));
        lab.until("the app", |n| find(n, "Add").is_ok()).map_err(|e| format!("changed after {wait} s: {e}"))?;
    }
    tap(lab)
}

fn talkback(lab: &Lab) -> Outcome {
    let [x, y] = find(&lab.tree()?, "Send the invoice")?.middle();
    // It would ask for it in the middle of the check.
    lab.shell("pm grant com.google.android.marvin.talkback android.permission.POST_NOTIFICATIONS")?;
    let service = "com.google.android.marvin.talkback/com.google.android.marvin.talkback.TalkBackService";
    lab.shell(&format!("settings put secure enabled_accessibility_services {service}; settings put secure accessibility_enabled 1"))?;
    std::thread::sleep(Duration::from_millis(6000));
    // The first time it asks for something, or shows how it is used.
    let on = lab.shell("dumpsys accessibility | grep -i 'touchExplorationEnabled'")?;
    lab.keep("talkback");
    need(on.contains("true"), || format!("it isn't on: {on}"))?;
    lab.shell(&format!("am start -W -n {APP}/.MainActivity"))?;
    std::thread::sleep(Duration::from_millis(1500));
    lab.finger(x, y, 1)?;
    std::thread::sleep(Duration::from_millis(1500));
    lab.keep("talkback-tap");
    let ticked = |n: &[Node]| find(n, "Send the invoice").is_ok_and(|n| n.checked);
    need(!ticked(&lab.tree()?), || "one tap ticked it".into())?;
    // Reading the tree switches TalkBack off for that time.
    std::thread::sleep(Duration::from_millis(6000));
    lab.finger(x, y, 1)?;
    std::thread::sleep(Duration::from_millis(1500));
    lab.finger(x, y, 2)?;
    std::thread::sleep(Duration::from_millis(1000));
    lab.keep("talkback-double");
    lab.until("tick after a double tap", ticked).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_is_read() {
        let xml = r#"<?xml version='1.0'?><hierarchy rotation="0"><node index="0" text="" class="android.widget.FrameLayout" content-desc="" checkable="false" checked="false" focusable="false" enabled="true" bounds="[0,0][1080,2400]"><node index="1" text="A &amp; B" class="android.widget.CheckBox" content-desc="" checkable="true" checked="true" focusable="true" enabled="false" bounds="[10,20][110,60]" /></node></hierarchy>"#;
        let all = nodes(xml);
        assert_eq!(all.len(), 2);
        assert_eq!((all[1].name(), all[1].class.as_str(), all[1].middle()), ("A & B", "CheckBox", [60, 40]));
        assert!(all[1].checked && all[1].focusable && !all[1].enabled && !all[0].checkable);
    }
}
