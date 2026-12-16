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
