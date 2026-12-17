const { JSDOM } = require("jsdom"),
  fs = require("fs"),
  assert = require("node:assert");
const read = (p) => fs.readFileSync(p, "utf8");
const sent = [];
const timers = new Map();
let nextTimer = 0;
const { window: w } = new JSDOM(
  read("ui/index.html")
    .replace("/*JS*/", read("ui/app.js"))
    .replace("{{THEME}}", '{"active":"Dark","custom":[]}')
    .replace("{{BITS}}", "1000"),
  {
    runScripts: "dangerously",
    beforeParse(w) {
      w.ipc = { postMessage: (s) => sent.push(s) };
      w.HTMLDialogElement.prototype.close = function () { this.removeAttribute("open"); };
      w.HTMLDialogElement.prototype.showModal = function () { this.setAttribute("open", ""); };
      w.setTimeout = (fn) => { timers.set(++nextTimer, fn); return nextTimer; };
      w.clearTimeout = (id) => timers.delete(id);
    },
  },
);
const click = (s) => w.document.querySelector(s).click();
click("#launch");
assert.equal(sent.at(-1), "shell:read");
w.shellChanged({
  order: ["hide"],
  hide: { group: "Panel", title: "Hide", hint: "test", on: false },
});
click("#shellRows input");
assert.equal(sent.at(-1), "shell:hide:on");
// Watchdog: if the backend never answers, controls recover and roll back.
assert.equal(timers.size, 1);
assert.equal(w.document.querySelector("#shellRows input").disabled, true);
[...timers.values()][0]();
assert.equal(w.document.querySelector("#shellRows input").disabled, false);
assert.equal(w.document.querySelector("#shellRows input").checked, false);
assert.equal(
  w.document.getElementById("shellStatus").textContent,
  "No response from Velo. Try Refresh.",
);
click("#libraryTab");
w.packagesChanged([
  {
    name: "focus.velo",
    manifest: JSON.parse(read("examples/focus/manifest.json")),
    flags: "1000",
  },
]);
click("#list button");
w.shellChanged({
  order: ["hide"],
  hide: {
    group: "Panel",
    title: "Hide",
    hint: "test",
    on: false,
    backup: true,
  },
});
click("#shellRows button");
assert.equal(sent.at(-1), "shell:hide:on");
w.shellChanged({
  order: ["hide"],
  hide: { group: "Panel", title: "Hide", hint: "test", on: true, backup: true },
});
click("#shellRows button:last-child");
assert.equal(sent.at(-1), "shell:hide:restore");
click("#layoutTab");
w.layoutChanged({ titles: ["Test"], op: "list", saved: 0 });
click("[data-zone=center]");
assert.equal(sent.at(-1), "layout:center:0");
click("[data-zone=top-left]");
assert.equal(sent.at(-1), "layout:top-left:0");
click("[data-zone=monitor]");
assert.equal(sent.at(-1), "layout:monitor:0");
click("#libraryTab");
w.packagesChanged([
  {
    name: "test.velo",
    flags: "1000",
    manifest: {
      name: "Test",
      id: "test",
      version: "1",
      desktop: {},
      settings: [
        { key: "theme", type: "select", options: ["a", "b"], default: "b" },
        { key: "size", type: "slider", min: 0, max: 99, default: 42 },
        { key: "color", type: "color", default: "#123456" },
      ],
    },
  },
]);
click(".edit");
click("#apply");
assert.equal(
  sent.at(-1),
  'pkg:edit:test.velo:["1000",{"theme":"b","size":42,"color":"#123456"}]',
);

// Package signatures: badge text and the trust action.
const signedManifest = {
  name: "Signed",
  id: "signed",
  version: "1",
  desktop: {},
  settings: [],
};
w.confirm = () => true;
w.packagesChanged([
  {
    name: "signed.velo",
    flags: "1000",
    manifest: signedManifest,
    signature: "untrusted",
    signatureKey: "dev-key",
  },
]);
let badge = w.document.querySelector("#list .signature");
assert.equal(badge.hidden, false);
assert.ok(badge.textContent.includes("key not trusted"));
assert.ok(badge.textContent.includes("dev-key"));
click("#list .trust");
assert.equal(sent.at(-1), "pkg:trust:signed.velo");
w.packagesChanged([
  {
    name: "signed.velo",
    flags: "1000",
    manifest: signedManifest,
    signature: "trusted",
    signatureKey: "dev-key",
  },
]);
badge = w.document.querySelector("#list .signature");
assert.ok(badge.textContent.includes("trusted key"));
assert.equal(w.document.querySelector("#list .trust"), null);
w.packagesChanged([
  { name: "plain.velo", flags: "1000", manifest: signedManifest, signature: "unsigned" },
]);
assert.equal(w.document.querySelector("#list .signature").hidden, true);

// Unsigned packages: enabling requires the risk dialog; cancel rolls back.
const unsignedItem = {
  name: "u.velo",
  flags: "0000",
  runnable: true,
  manifest: { name: "U", id: "u", version: "1", desktop: {}, settings: [] },
  signature: "unsigned",
  acknowledged: false,
};
w.packagesChanged([unsignedItem]);
let toggle = w.document.querySelector("#list input");
const before = sent.length;
toggle.checked = true;
toggle.onchange();
assert.equal(sent.length, before); // nothing sent until confirmed
assert.equal(w.document.getElementById("risk").open, true);
click("#riskCancel");
assert.equal(w.document.getElementById("risk").open, false);
assert.equal(w.document.querySelector("#list input").checked, false);
// Continue with "don't ask again": ack is stored, then the action is sent.
toggle = w.document.querySelector("#list input");
toggle.checked = true;
toggle.onchange();
w.document.getElementById("riskSkip").checked = true;
click("#riskContinue");
assert.equal(sent.at(-2), "pkg:ack:u.velo");
assert.equal(sent.at(-1), "pkg:1000:u.velo");
// The package watchdog restores the last known state when nothing answers.
const pkgTimerId = Math.max(...timers.keys());
timers.get(pkgTimerId)();
assert.equal(w.document.querySelector("#list input").checked, false);
assert.equal(
  w.document.getElementById("error").textContent,
  "No response from Velo. Try again.",
);
// Acknowledged unsigned packages act without a dialog.
w.packagesChanged([{ ...unsignedItem, acknowledged: true }]);
toggle = w.document.querySelector("#list input");
toggle.checked = true;
toggle.onchange();
assert.equal(w.document.getElementById("risk").open, false);
assert.equal(sent.at(-1), "pkg:1000:u.velo");

// Invalid signatures block the toggle, run and edit controls.
w.packagesChanged([
  { ...unsignedItem, signature: "invalid", signatureKey: "bad-key" },
]);
assert.equal(w.document.querySelector("#list input").disabled, true);
assert.equal(w.document.querySelector("#list .run").disabled, true);
assert.equal(w.document.querySelector("#list .edit").disabled, true);
assert.ok(w.document.querySelector("#list .signature").textContent.includes("blocked"));

// Trusted keys management in settings.
const keyHex = "ab".repeat(32);
w.keysChanged([{ key: keyHex, packages: ["Focus"] }]);
assert.equal(w.document.getElementById("keysEmpty").hidden, true);
assert.ok(w.document.querySelector("#keys .card").textContent.includes("Focus"));
click("#keys button");
assert.equal(sent.at(-1), "keys:revoke:" + keyHex);
w.keysChanged([]);
assert.equal(w.document.getElementById("keysEmpty").hidden, false);

// Update checks: manual button, result rendering and the release link.
click("#checkUpdate");
assert.equal(sent.at(-1), "updates");
w.updateChecked({ current: "0.2.0", latest: "0.3.0", update: true });
assert.equal(w.document.getElementById("getUpdate").hidden, false);
click("#getUpdate");
assert.equal(sent.at(-1), "releases");
w.updateChecked({ current: "0.2.0", latest: "0.2.0", update: false });
assert.equal(w.document.getElementById("getUpdate").hidden, true);

// Settings bits: extensions, update checks, reserved, always on top.
click("#home");
click("#settings");
const boxes = w.document.querySelectorAll("#extensions label input");
assert.equal(boxes.length, 3);
boxes[1].checked = true;
boxes[1].onchange();
click("#save");
assert.equal(sent.at(-1), "save:1100");
w.saved(true);
boxes[2].checked = true;
boxes[2].onchange();
click("#save");
assert.equal(sent.at(-1), "save:1101");
w.saved(true);

// Save watchdog: a stuck "Saving…" recovers when the backend never answers.
boxes[2].checked = false;
boxes[2].onchange();
click("#save");
const saveTimerId = Math.max(...timers.keys());
timers.get(saveTimerId)();
assert.equal(w.document.getElementById("save").disabled, false);
assert.equal(
  w.document.getElementById("status").textContent,
  "No response from Velo. Try saving again.",
);
// Regression: a late backend answer after the watchdog must not corrupt state.
w.saved(true);
assert.equal(w.document.getElementById("status").textContent, "Saved");
click("#settings"); // reopens settings; reads the stored bits without crashing
assert.equal(w.document.getElementById("status").textContent, "Ready");

// Desktop preview: reflects the shell state and pending checkbox changes.
click("#back");
click("#launch");
click("#previewToggle");
assert.equal(w.document.getElementById("preview").hidden, false);
const previewState = {
  order: ["hide", "left", "dark", "seconds", "icons", "search"],
  hide: { group: "Taskbar", title: "Auto-hide", hint: "", on: false },
  left: { group: "Taskbar", title: "Left", hint: "", on: true },
  dark: { group: "Appearance", title: "Dark", hint: "", on: true },
  seconds: { group: "Taskbar", title: "Seconds", hint: "", on: false },
  icons: { group: "Desktop", title: "Icons", hint: "", on: true },
  search: { group: "Taskbar", title: "Search", hint: "", on: true },
};
w.shellChanged(previewState);
const pvBar = w.document.getElementById("pvTaskbar");
assert.equal(pvBar.classList.contains("light"), false);
assert.equal(pvBar.classList.contains("center"), false);
assert.equal(w.document.getElementById("pvSeconds").hidden, true);
assert.equal(w.document.getElementById("pvIcons").hidden, false);
// Toggling a checkbox previews the pending value before the backend answers.
const secondsInput = w.document.querySelector('[data-focus="shell:seconds"]');
secondsInput.checked = true;
secondsInput.onchange();
assert.equal(sent.at(-1), "shell:seconds:on");
assert.equal(w.document.getElementById("pvSeconds").hidden, false);
// The confirmed backend state wins over the optimistic preview.
w.shellChanged({ ...previewState, seconds: { ...previewState.seconds, on: false } });
assert.equal(w.document.getElementById("pvSeconds").hidden, true);
click("#previewToggle");
assert.equal(w.document.getElementById("preview").hidden, true);

// Appearance: built-in themes, live editor preview, persistence and rollback.
click("#home");
click("#settings");
click("[data-tab=appearance]");
let themeCards = w.document.querySelectorAll("#themes .card");
assert.equal(themeCards.length, 3);
themeCards[1].querySelector("button").click(); // Apply Light
assert.equal(sent.at(-1), 'theme:save:{"active":"Light","custom":[]}');
assert.equal(
  w.document.documentElement.style.getPropertyValue("--bg"),
  "#f3f3f3",
);
assert.equal(w.document.documentElement.style.colorScheme, "light");
w.themeSaved(true);
assert.equal(w.document.getElementById("themeStatus").textContent, "Theme saved");
// Create a custom theme; edits preview live while the dialog is open.
click("#newTheme");
assert.equal(w.document.getElementById("themeEditor").open, true);
w.document.getElementById("themeName").value = "Mine";
const colorInputs = w.document.querySelectorAll("#themeColors input");
assert.equal(colorInputs.length, 5);
colorInputs[0].value = "#101418";
colorInputs[0].oninput();
assert.equal(
  w.document.documentElement.style.getPropertyValue("--bg"),
  "#101418",
);
click("#themeSave");
assert.equal(w.document.getElementById("themeEditor").open, false);
assert.ok(sent.at(-1).startsWith('theme:save:{"active":"Mine","custom":[{"name":"Mine"'));
w.themeSaved(true);
themeCards = w.document.querySelectorAll("#themes .card");
assert.equal(themeCards.length, 4);
assert.ok(themeCards[3].classList.contains("active"));
// Cancel restores the saved theme instead of keeping the live preview.
themeCards[3].querySelectorAll("button")[1].click(); // Edit
colorInputs[0].value = "#ffffff";
colorInputs[0].oninput();
click("#themeCancel");
assert.equal(
  w.document.documentElement.style.getPropertyValue("--bg"),
  "#101418",
);
// Reserved and duplicate names are rejected inside the editor.
click("#newTheme");
w.document.getElementById("themeName").value = "Dark";
click("#themeSave");
assert.equal(w.document.getElementById("themeEditor").open, true);
assert.ok(w.document.getElementById("themeError").textContent.includes("reserved"));
w.document.getElementById("themeName").value = "Mine";
click("#themeSave");
assert.ok(w.document.getElementById("themeError").textContent.includes("already exists"));
click("#themeCancel");
// Export requests the backend dialog; import errors surface as text.
themeCards[0].querySelectorAll("button")[1].click(); // Export Dark (built-ins: Apply, Export)
assert.equal(sent.at(-1), "theme:export:Dark");
w.themeExported(true);
assert.equal(w.document.getElementById("themeStatus").textContent, "Theme exported");
w.themeChanged("Not a Velo theme file");
assert.equal(w.document.getElementById("themeStatus").textContent, "Not a Velo theme file");
// A failed save rolls the UI back to the last persisted store.
themeCards[0].querySelector("button").click(); // Apply Dark
w.themeSaved(false);
assert.equal(w.document.getElementById("themeStatus").textContent, "Failed to save the theme");
assert.equal(
  w.document.documentElement.style.getPropertyValue("--bg"),
  "#101418",
);
// Delete the custom theme; the active theme falls back to Dark.
themeCards = w.document.querySelectorAll("#themes .card");
themeCards[3].querySelectorAll("button")[1].click(); // Edit Mine
click("#themeDelete");
assert.equal(w.document.getElementById("themeEditor").open, false);
assert.ok(sent.at(-1).startsWith('theme:save:{"active":"Dark","custom":[]}'));
w.themeSaved(true);
assert.equal(w.document.querySelectorAll("#themes .card").length, 3);

// Clear the pending shell-response watchdog so the test process can exit.
w.shellChanged({ order: [], error: "" });
