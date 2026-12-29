//! Every page of the gallery and every popup on it: does the browser's accessibility tree say what egui says?

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{json, Value};

use crate::lab::{text, Driver, Page};

const PAGES: usize = 39;

/// egui's role, and Chrome's name of what it should be. What isn't here is only a container or a text.
const ROLES: &[(&str, &str)] = &[
    ("Alert", "alert"),
    ("AlertDialog", "alertdialog"),
    ("Button", "button"),
    ("CheckBox", "checkbox"),
    ("ColumnHeader", "columnheader"),
    ("ComboBox", "combobox"),
    ("Dialog", "dialog"),
    ("EditableComboBox", "combobox"),
    ("Grid", "grid"),
    ("GridCell", "gridcell"),
    ("Group", "group"),
    ("Heading", "heading"),
    ("Image", "image"),
    ("Link", "link"),
    ("ListBox", "listbox"),
    ("ListBoxOption", "option"),
    ("Menu", "menu"),
    ("MenuBar", "menubar"),
    ("MenuItem", "menuitem"),
    ("MenuItemCheckBox", "menuitemcheckbox"),
    ("MenuItemRadio", "menuitemradio"),
    ("Meter", "meter"),
    ("MultilineTextInput", "textbox"),
    ("PasswordInput", "textbox"),
    ("ProgressIndicator", "progressbar"),
    ("RadioButton", "radio"),
    ("RadioGroup", "radiogroup"),
    ("Region", "region"),
    ("Row", "row"),
    ("RowHeader", "rowheader"),
    ("SearchInput", "searchbox"),
    ("Slider", "slider"),
    ("SpinButton", "spinbutton"),
    ("Splitter", "separator"),
    ("Status", "status"),
    ("Switch", "switch"),
    ("Tab", "tab"),
    ("TabList", "tablist"),
    ("TabPanel", "tabpanel"),
    ("TextInput", "textbox"),
    ("Toolbar", "toolbar"),
    ("Tooltip", "tooltip"),
    ("Tree", "tree"),
    ("TreeItem", "treeitem"),
];

/// What is another in the browser, and stays so. `role: what`, as the table has it.
const KNOWN: &[&str] = &[
    // One that is still loading. It says that it is busy, as ARIA wants it; Chrome sees no list without options.
    "ListBox: is a \"group\"",
];

/// By role and what is wrong: how often, and where first.
type Faults = BTreeMap<String, (usize, String)>;

/// Are all faults known ones, and all known ones still there?
pub fn all(driver: &Driver, site: &str) -> Result<bool, String> {
    let mut faults = Faults::new();
    let mut inner = Vec::new();
    println!("\n| Page of the gallery | Scenes | Controls | Not as egui says |\n|---|---|---|---|");
    for page in 0..PAGES {
        let url = format!("{site}?bisque&scene=gallery&show={page}");
        let open = || Page::open(driver, &url);
        let p = open()?;
        let title = p.js("return window.labModule.title()")?;
        let before: usize = faults.values().map(|f| f.0).sum();
        let (mut controls, mut scenes) = compare(&p, &format!("{title}"), &mut faults).map(|n| (n, 1))?;
        // What opens something, and isn't open. Its id is the same each time the page is loaded.
        let openers = |p: &Page| -> Result<Vec<String>, String> {
            let found = p.js("return [...D.querySelectorAll('[data-egui-accesskit] [data-accesskit-id][aria-expanded=\"false\"]')].filter(e => !e.closest('[inert]') && e.getAttribute('aria-disabled') !== 'true' && !e.disabled).map(e => e.getAttribute('data-accesskit-id'))")?;
            Ok(found.as_array().into_iter().flatten().filter_map(|id| id.as_str().map(str::to_owned)).collect())
        };
        let on_page = openers(&p)?;
        let mut seen: HashSet<String> = on_page.iter().cloned().collect();
        // What to open one after the other. What comes up in a popup and opens something itself is one more: a menu in a menu.
        let mut ways: Vec<Vec<String>> = on_page.into_iter().map(|id| vec![id]).collect();
        let mut next = 0;
        while let Some(way) = ways.get(next).cloned() {
            next += 1;
            let p = open()?;
            let mut names = Vec::new();
            for id in &way {
                let name = p.js(&format!("const e = D.querySelector('[data-egui-accesskit] [data-accesskit-id=\"{id}\"]'); if (!e) return null; const n = e.getAttribute('aria-label') || e.textContent; e.click(); return n"))?;
                names.push(name.as_str().ok_or_else(|| format!("{title}: after {names:?} there is no {id} to open"))?.to_owned());
                // Something on some pages always moves.
                drop(p.rest());
            }
            controls += compare(&p, &format!("{title}, open {}", names.join(" > ")), &mut faults)?;
            scenes += 1;
            if way.len() > 1 {
                inner.push(names.join(" > "));
            }
            for id in openers(&p)? {
                if seen.insert(id.clone()) {
                    ways.push(way.iter().cloned().chain([id]).collect());
                }
            }
        }
        let after: usize = faults.values().map(|f| f.0).sum();
        println!("| {} | {scenes} | {controls} | {} |", title.as_str().unwrap_or_default(), after - before);
    }
    println!("\nOpened inside of something open: {}", inner.join(", "));
    println!("\n| What | How often | First seen |\n|---|---|---|");
    for (what, (n, example)) in &faults {
        let known = if KNOWN.contains(&what.as_str()) { " (known)" } else { "" };
        println!("| {what}{known} | {n} | {example} |");
    }
    let new = faults.keys().filter(|f| !KNOWN.contains(&f.as_str())).count();
    let gone: Vec<_> = KNOWN.iter().filter(|k| !faults.contains_key(**k)).collect();
    if !gone.is_empty() {
        println!("\nNOT AS EXPECTED, no longer wrong: {gone:?}");
    }
    if inner.is_empty() {
        println!("\nNOT AS EXPECTED: no menu in a menu was opened");
    }
    Ok(new == 0 && gone.is_empty() && !inner.is_empty())
}

/// How many controls were compared.
fn compare(p: &Page, scene: &str, faults: &mut Faults) -> Result<usize, String> {
    let egui = p.js("return window.labModule.tree()")?;
    let egui: Value = serde_json::from_str(egui.as_str().unwrap_or_default()).map_err(|e| format!("{scene}: egui's tree: {e}"))?;
    let nodes = egui["nodes"].as_array().ok_or("egui gave no tree")?;
    let id = |n: &Value| n["id"].as_str().unwrap_or_default().to_owned();
    let by_id: HashMap<String, &Value> = nodes.iter().map(|n| (id(n), n)).collect();
    let below = |from: &Value| {
        let mut all = vec![id(from)];
        let mut next = 0;
        while let Some(n) = all.get(next).and_then(|i| by_id.get(i)) {
            all.extend(n["children"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_owned)));
            next += 1;
        }
        all
    };
    let hidden: HashSet<String> = nodes.iter().filter(|n| n["hidden"] == true).flat_map(below).collect();
    // The page behind a modal dialog isn't there. The one that opened last is the last.
    let modal: Option<HashSet<String>> = nodes.iter().rfind(|n| n["modal"] == true).map(|m| below(m).into_iter().collect());

    p.cdp("DOM.enable", json!({}))?;
    let dom = p.cdp("DOM.getFlattenedDocument", json!({"depth": -1, "pierce": true}))?;
    let mut elements: HashMap<String, (Value, HashMap<String, String>)> = HashMap::new();
    for n in dom["nodes"].as_array().into_iter().flatten() {
        let all: Vec<&str> = n["attributes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let all: HashMap<String, String> = all.as_chunks::<2>().0.iter().map(|[name, value]| ((*name).to_owned(), (*value).to_owned())).collect();
        if let Some(id) = all.get("data-accesskit-id") {
            elements.insert(id.clone(), (n["backendNodeId"].clone(), all));
        }
    }
    let tree = p.cdp("Accessibility.getFullAXTree", json!({}))?;
    let told: HashMap<String, &Value> =
        tree["nodes"].as_array().into_iter().flatten().filter(|n| n["ignored"] != true).map(|n| (n["backendDOMNodeId"].to_string(), n)).collect();

    let mut compared = 0;
    for n in nodes {
        let role = n["role"].as_str().unwrap_or_default();
        let Some((_, should)) = ROLES.iter().find(|r| r.0 == role) else { continue };
        let me = id(n);
        if hidden.contains(&me) || modal.as_ref().is_some_and(|m| !m.contains(&me)) {
            continue;
        }
        // Only a text: it is said beside the app.
        if matches!(role, "Status" | "Alert") && n["children"].as_array().is_none_or(Vec::is_empty) {
            continue;
        }
        compared += 1;
        let name = n["name"].as_str().unwrap_or_default();
        // What is wrong, and what both say.
        let mut fault = |what: String, both: Option<[String; 2]>| {
            let entry = faults.entry(format!("{role}: {what}")).or_insert_with(|| (0, String::new()));
            entry.0 += 1;
            if entry.0 == 1 {
                let both = both.map_or_else(String::new, |[egui, browser]| format!(", egui {egui}, browser {browser}"));
                entry.1 = format!("{scene}: {name:?}{both}").replace('|', "/").replace('\n', " ");
            }
        };
        let Some((node, attributes)) = elements.get(&me) else {
            fault("no element".into(), None);
            continue;
        };
        let Some(ax) = told.get(&node.to_string()) else {
            fault("the browser leaves it out".into(), None);
            continue;
        };
        let is = text(&ax["role"]);
        if is != *should {
            fault(format!("is a {is:?}"), None);
        }
        let prop =
            |name: &str| ax["properties"].as_array().into_iter().flatten().find(|p| p["name"] == name).map(|p| text(&p["value"])).filter(|v| !v.is_empty());
        let clean = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let is = text(&ax["name"]);
        // A row or a heading has the name of what is in it.
        if !name.is_empty() && clean(&is) != clean(name) {
            fault(if is.is_empty() { "has lost its name".into() } else { "has another name".into() }, Some([name.to_owned(), is]));
        }
        let description = n["description"].as_str().unwrap_or_default();
        if clean(&text(&ax["description"])) != clean(description) {
            fault("has another description".into(), Some([description.to_owned(), text(&ax["description"])]));
        }
        let yes = |v: &Value| *v == true;
        for (what, egui, browser) in [
            ("disabled", yes(&n["disabled"]), prop("disabled")),
            ("required", yes(&n["required"]), prop("required")),
            // Chrome's tree doesn't list it for most.
            ("read-only", yes(&n["readonly"]), attributes.get("aria-readonly").cloned()),
            ("multiselectable", yes(&n["multiselectable"]), prop("multiselectable")),
            ("modal", yes(&n["modal"]), prop("modal")),
            ("invalid", yes(&n["invalid"]), prop("invalid").filter(|v| v != "false")),
            ("busy", yes(&n["busy"]), prop("busy")),
            (
                "a stop for Tab",
                yes(&n["focusable"]) && !yes(&n["disabled"]),
                prop("focusable").filter(|_| attributes.get("tabindex").is_none_or(|t| t != "-1")),
            ),
        ] {
            let browser = browser.is_some_and(|v| v != "false");
            if egui != browser {
                fault(format!("{} {what}", if egui { "isn't" } else { "is, and not in egui," }), None);
            }
        }
        let expanded = n["expanded"].as_bool().map(|e| e.to_string());
        if expanded != prop("expanded") {
            fault("expanded".into(), Some([expanded, prop("expanded")].map(|v| format!("{v:?}"))));
        }
        let selected = n["selected"].as_bool().map(|e| e.to_string());
        // An option that says nothing is not selected in Chrome, or selected if it is the current one: ARIA has it so.
        if selected.is_some() && selected != prop("selected") {
            fault("selected".into(), Some([selected, prop("selected")].map(|v| format!("{v:?}"))));
        }
        let toggled = n["toggled"].as_str().map(str::to_owned);
        let checked = prop("checked").or_else(|| prop("pressed"));
        if toggled != checked {
            fault("on or off".into(), Some([toggled, checked].map(|v| format!("{v:?}"))));
        }
        let number = |v: Option<String>| v.and_then(|v| v.parse::<f64>().ok());
        for (what, egui, browser) in [
            ("value", n["now"].as_f64(), number(attributes.get("aria-valuenow").or_else(|| attributes.get("value")).cloned())),
            ("least value", n["min"].as_f64(), number(prop("valuemin"))),
            ("greatest value", n["max"].as_f64(), number(prop("valuemax"))),
            // They count from 0 in egui.
            ("level", n["level"].as_f64().map(|n| n + 1.0), number(prop("level"))),
            ("place", n["place"].as_f64().map(|n| n + 1.0), number(attributes.get("aria-posinset").cloned())),
        ] {
            let same = match (egui, browser) {
                (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * a.abs().max(1.0),
                (None, None) => true,
                // Chrome has limits of its own for a slider.
                (None, Some(_)) => what.ends_with("st value") || (what == "level" && role == "Heading"),
                (Some(_), None) => false,
            };
            if !same {
                fault(format!("its {what} is {}", if browser.is_none() { "lost" } else { "another" }), Some([egui, browser].map(|v| format!("{v:?}"))));
            }
        }
        if let Some(value) = n["value"].as_str().filter(|v| !v.is_empty()) {
            let is = [Some(text(&ax["value"])), attributes.get("aria-valuetext").cloned()];
            if !is.iter().flatten().any(|v| clean(v) == clean(value)) {
                let lost = is.iter().flatten().all(String::is_empty);
                fault(format!("the text of its value is {}", if lost { "lost" } else { "another" }), Some([value.to_owned(), format!("{is:?}")]));
            }
        }
    }
    Ok(compared)
}
