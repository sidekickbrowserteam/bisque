// Run in Firefox's own process: the tree that it gives to screen readers, in the words of Chrome's.
const service = Cc["@mozilla.org/accessibilityService;1"].getService(Ci.nsIAccessibilityService);
const R = Ci.nsIAccessibleRole, S = Ci.nsIAccessibleStates;
const words = new Map(Object.entries({
  PUSHBUTTON: "button", TOGGLE_BUTTON: "button", CHECKBUTTON: "checkbox", COMBOBOX: "combobox", EDITCOMBOBOX: "combobox",
  LISTBOX: "listbox", COMBOBOX_LIST: "listbox", OPTION: "option", COMBOBOX_OPTION: "option", DIALOG: "dialog",
  TEXT_LEAF: "StaticText", DOCUMENT: "RootWebArea",
}).filter(([r]) => R["ROLE_" + r] !== undefined).map(([r, word]) => [R["ROLE_" + r], word]));
const all = [];
const read = f => { try { return f() ?? "" } catch { return "" } };
const go = a => {
  const s = {}, x = {};
  a.getState(s, x);
  const is = state => (s.value & state) !== 0, more = state => (x.value & state) !== 0;
  const props = {};
  if (is(S.STATE_FOCUSABLE)) props.focusable = "true";
  if (is(S.STATE_EXPANDED) || is(S.STATE_COLLAPSED)) props.expanded = String(is(S.STATE_EXPANDED));
  if (is(S.STATE_CHECKABLE)) props.checked = String(is(S.STATE_CHECKED));
  if (is(S.STATE_PRESSED)) props.pressed = "true";
  if (is(S.STATE_SELECTABLE)) props.selected = String(is(S.STATE_SELECTED));
  if (more(S.EXT_STATE_MODAL)) props.modal = "true";
  const popup = read(() => a.attributes.getStringProperty("haspopup"));
  if (popup) props.hasPopup = popup;
  all.push({
    role: words.get(a.role) || service.getStringRole(a.role), name: read(() => a.name), value: read(() => a.value),
    description: read(() => a.description), props,
  });
  for (let i = 0; i < a.childCount; i++) go(a.getChildAt(i));
};
const page = service.getAccessibleFor(window.gBrowser.selectedBrowser);
if (page && page.firstChild) go(page.firstChild);
return all;
