const { JSDOM } = require("jsdom"),
  fs = require("fs"),
  assert = require("node:assert");
const read = (p) => fs.readFileSync(p, "utf8");
const sent = [];
const { window: w } = new JSDOM(
  read("ui/index.html")
    .replace("/*JS*/", read("ui/app.js"))
    .replace("{{BITS}}", "1000"),
  {
    runScripts: "dangerously",
    beforeParse(w) {
      w.ipc = { postMessage: (s) => sent.push(s) };
      w.HTMLDialogElement.prototype.close = () => {};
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
w.HTMLDialogElement.prototype.showModal = () => {};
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
const boxes = w.document.querySelectorAll("#preferences label input");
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

// Clear the pending shell-response watchdog so the test process can exit.
w.shellChanged({ order: [], error: "" });
