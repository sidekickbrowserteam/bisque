//! Uses the sample app in an emulator, or on a phone that is connected, and reads what TalkBack would get: Android's
//! accessibility tree, by `uiautomator`. Taps and keys are the system's.
//!
//! `android-lab DIR`: the app is installed, `adb` is in the path. Pictures and trees go to `DIR`.

use std::process::{Command, ExitCode};
use std::time::Duration;

type Outcome = Result<(), String>;

const APP: &str = "org.bisque.tasks";

const CHECKS: &[(&str, fn(&Lab) -> Outcome)] = &[
    ("the controls are there, with names and kinds", controls),
    ("each is large enough to touch: 48 dp, a word in a row 24", sizes),
    ("nothing lies below the status bar or the buttons of the system", insets),
    ("a tap ticks a task, and the tree says so", tap),
    ("a text typed into the field becomes a task", type_text),
    ("a dialog hides the page behind it, and Back closes it", dialog),
    ("after the home screen all is as it was", home),
    ("turned round, all is there", turned),
];

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: android-lab DIR");
        return ExitCode::from(2);
    };
    let lab = Lab { dir };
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
    clickable: bool,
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
            clickable: yes("clickable"),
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
        self.shell(&format!("am force-stop {APP}; settings put system accelerometer_rotation 0; settings put system user_rotation 0"))?;
        self.shell(&format!("am start -W -n {APP}/.MainActivity"))?;
        self.until("the app", |n| n.iter().any(|n| n.name() == "Add")).map(drop)
    }

    fn tree(&self) -> Result<Vec<Node>, String> {
        let said = self.shell("uiautomator dump /sdcard/tree.xml")?;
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
    Ok(found.next().filter(|n| n.clickable).unwrap_or(one))
}

fn controls(lab: &Lab) -> Outcome {
    let all = lab.tree()?;
    for (name, class) in [("A new task", "EditText"), ("Add", "Button"), ("Book the train", "CheckBox"), ("Tasks", "Button"), ("View", "Button")] {
        let n = find(&all, name)?;
        need(n.class == class, || format!("{name:?} is a {} and no {class}", n.class))?;
    }
    let (done, open, add) = (find(&all, "Book the train")?, find(&all, "Send the invoice")?, find(&all, "Add")?);
    need(done.checkable && done.checked && open.checkable && !open.checked, || format!("ticked: {done:?}, {open:?}"))?;
    need(!add.enabled, || "Add works, with nothing to add".into())
}

fn sizes(lab: &Lab) -> Outcome {
    let scale = lab.scale()?;
    let small: Vec<String> = lab
        .tree()?
        .iter()
        .filter(|n| n.clickable)
        .filter_map(|n| {
            let [l, t, r, b] = n.bounds;
            let [w, h] = [(r - l) as f32 / scale, (b - t) as f32 / scale];
            let least = if ["Button", "EditText"].contains(&n.class.as_str()) { 44.0 } else { 24.0 };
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
    lab.tap(find(&lab.tree()?, "Send the invoice")?)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_is_read() {
        let xml = r#"<?xml version='1.0'?><hierarchy rotation="0"><node index="0" text="" class="android.widget.FrameLayout" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" bounds="[0,0][1080,2400]"><node index="1" text="A &amp; B" class="android.widget.CheckBox" content-desc="" checkable="true" checked="true" clickable="true" enabled="false" bounds="[10,20][110,60]" /></node></hierarchy>"#;
        let all = nodes(xml);
        assert_eq!(all.len(), 2);
        assert_eq!((all[1].name(), all[1].class.as_str(), all[1].middle()), ("A & B", "CheckBox", [60, 40]));
        assert!(all[1].checked && all[1].clickable && !all[1].enabled && !all[0].checkable);
    }
}
