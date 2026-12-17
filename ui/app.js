const byId = id => document.getElementById(id);
const send = action => window.ipc.postMessage(action);

document.querySelector('header').onmousedown = event => {
  if (event.target.closest('button')) return;
  if (event.detail === 2) return send("max");
  if (event.button === 0 && !event.target.closest('button')) send('drag');
};
const panel = byId('preferences');
const inputs = [...panel.querySelectorAll('label input')];
const tabs = panel.querySelectorAll('[data-tab]');
const query = byId('query');
const statusLine = byId('status');
let stored = '{{BITS}}';
let pending = null;
// Settings bit positions: extensions, update checks, reserved, always on top.
const BIT_INDEX = [0, 1, 3];
const bits = () => `${Number(inputs[0].checked)}${Number(inputs[1].checked)}0${Number(inputs[2].checked)}`;

function selectTab(name) {
  for (const tab of tabs) {
    const active = tab.dataset.tab === name;
    tab.classList.toggle('active', active);
    byId(tab.dataset.tab).hidden = !active;
  }
}
for (const tab of tabs) tab.onclick = () => {
  selectTab(tab.dataset.tab);
  if (tab.dataset.tab === 'extensions') send('keys:list');
};
query.oninput = () => {
  selectTab('extensions');
  const text = query.value.trim().toLowerCase();
  const matches = inputs.map(input => {
    const card = input.parentElement;
    card.hidden = !card.textContent.toLowerCase().includes(text);
    return !card.hidden;
  });
  const headings = panel.querySelectorAll('h2');
  headings[0].hidden = byId('note').hidden = !(matches[0] || matches[1]);
  headings[1].hidden = !matches[2];
  const keysSection = byId('keysSection');
  keysSection.hidden = !!text && !keysSection.textContent.toLowerCase().includes(text);
  byId('empty').hidden = matches.some(Boolean) || !keysSection.hidden;
};

function navigate(tab) {
  if (pending !== null) return;
  const open = Boolean(tab);
  if (open) {
    inputs.forEach((input, index) => input.checked = stored[BIT_INDEX[index]] === '1');
    query.value = '';
    query.oninput();
    selectTab(tab);
    statusLine.textContent = 'Ready';
    if (tab === 'extensions') send('keys:list');
  } else if (bits() !== stored && !confirm('Close without saving changes?')) return;
  panel.hidden = !open;
  document.querySelector('main').hidden = open;
  byId('caption').textContent = open ? 'Velo Settings' : 'Velo';
  send(open ? 'settings' : 'home');
}
byId('close').onclick = () => panel.hidden ? send('close') : navigate();
byId('back').onclick = () => navigate();
byId('min').onclick = () => send('min');
byId('max').onclick = () => send('max');
byId('community').onclick = () => send('github');
byId('about').onclick = () => navigate('info');
byId('settings').onclick = () => navigate('extensions');
for (const input of inputs) input.onchange = () => {
  statusLine.textContent = bits() === stored ? 'Ready' : 'Unsaved changes';
};
let saveTimer = null;
byId('save').onclick = () => {
  pending = bits();
  byId('save').disabled = true;
  statusLine.textContent = 'Saving…';
  // Recover if the backend never answers instead of staying stuck on "Saving…".
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    pending = null;
    byId('save').disabled = false;
    statusLine.textContent = 'No response from Velo. Try saving again.';
  }, 15000);
  send('save:' + pending);
};
function saved(ok) {
  clearTimeout(saveTimer);
  if (ok) { stored = pending; if (stored[0] === "0") results.clear(); }
  pending = null;
  byId('save').disabled = false;
  statusLine.textContent = !ok ? 'Failed to save settings' :
    bits() === stored ? 'Saved' : 'Unsaved changes';
}

for (const direction of ['n','s','e','w','ne','nw','se','sw']) {
  const edge = document.createElement('div');
  edge.className = 'edge ' + direction;
  edge.style.cursor = direction + '-resize';
  edge.onmousedown = event => {
    if (event.button === 0) send('resize:' + direction);
  };
  document.body.append(edge);
}

const manager = byId('manager');
const menu = document.querySelector('main');
const options = byId('options');
const results = new Map();
const switches = [...options.querySelectorAll('input')];
byId('launch').onclick = () => {
  menu.hidden = true;
  manager.hidden = false;
  send('manager');
  showLibrary(false);
};
byId('home').onclick = () => {
  manager.hidden = true;
  menu.hidden = false;
  send('home');
};
byId('install').onclick = () => send('pkg:install');
byId('cancel').onclick = () => options.close();
function editPackage(item) {
  byId('name').textContent = `${item.manifest.name} · ${item.manifest.version}`;
  byId('editError').textContent = '';
  switches[0].parentElement.hidden = !item.runnable;
  const fields = byId('fields');
  fields.replaceChildren();
  const controls = item.manifest.settings.map(setting => {
    const row = document.createElement('label');
    row.className = 'card';
    row.textContent = setting.title || setting.key;
    if (setting.description) {
      const help = document.createElement('small');
      help.textContent = setting.description;
      row.append(help);
    }
    const input = document.createElement(setting.type === 'select' ? 'select' : 'input');
    const value = Object.hasOwn(item.values ?? {}, setting.key) ? item.values[setting.key] : setting.default;
    if (setting.type === 'boolean') {
      input.type = 'checkbox';
      input.checked = value;
    } else {
      if (setting.type === 'select') {
        for (const choice of setting.options) input.add(new Option(choice, choice));
      } else if (setting.type === 'slider') {
        input.type = 'range';
        input.min = setting.min;
        input.max = setting.max;
        const number = document.createElement('output');
        number.textContent = value;
        input.oninput = () => number.textContent = input.value;
        row.append(number);
      } else input.type = ({string:'text',color:'color'})[setting.type] || 'number';
      input.value = value;
    }
    row.append(input);
    fields.append(row);
    return [setting.key, input];
  });
  switches.forEach((input, i) => input.checked = item.flags[i + 1] === '1');
  byId('apply').onclick = () => {
    const flags = item.flags[0] + Number(switches[0].checked) + '00';
    const values = Object.fromEntries(controls.map(([key, input]) => [key,
      input.type === 'checkbox' ? input.checked : ['range','number'].includes(input.type) ? input.valueAsNumber : input.value]));
    send(`pkg:edit:${item.name}:${JSON.stringify([flags, values])}`);
  };
  options.showModal();
}
const risk = byId('risk');
let riskAction = null;
let pkgTimer = null;
let lastPackages = [];
function armPkgWatchdog() {
  clearTimeout(pkgTimer);
  pkgTimer = setTimeout(() => {
    if (lastPackages.length) packagesChanged(lastPackages);
    byId('error').textContent = 'No response from Velo. Try again.';
  }, 15000);
}
// Unsigned packages need an explicit risk confirmation before enable/run.
function withRisk(item, action) {
  if (item.signature !== 'unsigned' || item.acknowledged) {
    armPkgWatchdog();
    send(action);
    return;
  }
  riskAction = { name: item.name, action };
  byId('riskText').textContent = `"${item.manifest?.name ?? item.name}" is not signed, so its author cannot be verified. Continue at your own risk?`;
  byId('riskSkip').checked = false;
  risk.showModal();
}
byId('riskCancel').onclick = () => {
  risk.close();
  if (lastPackages.length) packagesChanged(lastPackages);
};
byId('riskContinue').onclick = () => {
  risk.close();
  if (byId('riskSkip').checked) send('pkg:ack:' + riskAction.name);
  armPkgWatchdog();
  send(riskAction.action);
};
function packagesChanged(result) {
  clearTimeout(pkgTimer);
  if (options.open && typeof result === 'string') {
    byId('editError').textContent = result;
    return;
  }
  options.close();
  byId('error').textContent = typeof result === 'string' ? result : '';
  if (!Array.isArray(result)) return;
  lastPackages = result;
  const names = new Set(result.map(item => item.name));
  for (const key of results.keys()) if (!names.has(key)) results.delete(key);
  const enabled = stored[0] === '1';
  const count = result.filter(item => item.flags?.[0] === '1').length;
  byId('counter').textContent = enabled ? `Enabled: ${count} of ${result.length}` : 'Extensions are disabled in settings';
  byId('blank').hidden = result.length !== 0;
  const list = byId('list');
  const scroll = list.scrollTop;
  const focused = document.activeElement?.dataset?.focus;
  list.replaceChildren();
  for (const item of result) {
    const card = byId('package').content.cloneNode(true);
    card.querySelector('strong').textContent = item.manifest?.name ?? item.name;
    card.querySelector('small').textContent = item.error ?? `${item.manifest.version} · ${item.manifest.id} · ${item.manifest.architecture || "Windows"}`;
    if (item.manifest) {
      const m = item.manifest;
      const meta = card.querySelector('small');
      meta.textContent = [meta.textContent, m.author, m.category, m.description].filter(Boolean).join(' · ');
      const conflicts = result.filter(other => other !== item && other.flags?.[0] === '1' &&
        Object.entries(m.desktop).some(([key, v]) => other.manifest && other.manifest.desktop[key] === !v));
      if (conflicts.length) meta.textContent += ' · Conflicting values: ' + conflicts.map(c => c.manifest.name).join(', ');
    }
    const blocked = item.signature === 'invalid';
    const toggle = card.querySelector('input');
    toggle.checked = enabled && item.flags?.[0] === '1';
    toggle.disabled = !enabled || !!item.error || blocked;
    toggle.dataset.focus = 'toggle:' + item.name;
    const edit = card.querySelector('.edit');
    edit.disabled = !!item.error || blocked;
    edit.dataset.focus = 'edit:' + item.name;
    const run = card.querySelector('.run');
    run.disabled = !toggle.checked || !item.runnable || blocked;
    run.dataset.focus = 'run:' + item.name;
    run.onclick = () => withRisk(item, 'pkg:run:' + item.name);
    if (Object.keys(item.manifest?.desktop ?? {}).length) {
      const preset = document.createElement('button');
      preset.textContent = 'Profile';
      preset.disabled = !toggle.checked;
      preset.dataset.focus = 'profile:' + item.name;
      preset.onclick = () => showLibrary(false, item.manifest);
      run.before(preset);
      run.hidden = !item.runnable;
    }
    const output = card.querySelector('output');
    const signature = JSON.stringify([item.manifest, item.values]);
    if (!toggle.checked || results.get(item.name)?.signature !== signature) results.delete(item.name);
    if (item.output !== undefined || item.failure) {
      results.set(item.name, {signature, text: item.failure ? `Error: ${item.failure}` : item.output});
    }
    output.textContent = results.get(item.name)?.text ?? (!item.runnable && !item.error && !run.hidden ? 'Sources without main.wasm' : '');
    output.hidden = !output.textContent;
    const badge = card.querySelector('.signature');
    const signatureText = {trusted: 'Signed · trusted key', untrusted: 'Signed · key not trusted yet',
      invalid: 'Signature check failed · blocked'}[item.signature];
    if (signatureText) {
      badge.textContent = signatureText + (item.signatureKey ? ` · ${item.signatureKey}` : '');
      badge.hidden = false;
    }
    if (item.signature === 'untrusted') {
      const trust = document.createElement('button');
      trust.className = 'trust';
      trust.textContent = 'Trust this key';
      trust.dataset.focus = 'trust:' + item.name;
      trust.onclick = () => {
        if (confirm(`Trust key "${item.signatureKey}" for every package signed with it?`)) {
          armPkgWatchdog();
          send('pkg:trust:' + item.name);
        }
      };
      card.querySelector('.actions').prepend(trust);
    }
    toggle.onchange = () => {
      const flags = Number(toggle.checked) + item.flags.slice(1);
      const action = `pkg:${flags}:${item.name}`;
      // Keep the user's choice visible; the backend response (or the watchdog) re-renders.
      toggle.disabled = true;
      if (toggle.checked) withRisk(item, action);
      else { armPkgWatchdog(); send(action); }
    };
    edit.onclick = () => editPackage(item);
    const remove = card.querySelector('.remove');
    remove.dataset.focus = 'remove:' + item.name;
    remove.onclick = () => {
      if (confirm(`Remove "${item.name}" from Velo?`)) send('pkg:remove:' + item.name);
    };
    list.append(card);
  }
  filterPackages();
  list.scrollTop = scroll;
  if (focused) list.querySelector(`[data-focus="${CSS.escape(focused)}"]`)?.focus();
}
function keysChanged(data) {
  const box = byId('keys');
  box.replaceChildren();
  const empty = byId('keysEmpty');
  if (typeof data === 'string') {
    empty.textContent = data;
    empty.hidden = false;
    return;
  }
  empty.textContent = 'No trusted keys pinned yet. Signed packages offer a "Trust this key" button in the library.';
  empty.hidden = data.length !== 0;
  for (const entry of data) {
    const row = document.createElement('div');
    row.className = 'card';
    const info = document.createElement('div');
    info.textContent = entry.key.slice(0, 16) + '…';
    info.title = entry.key;
    const help = document.createElement('small');
    help.textContent = entry.packages.length ? 'Used by: ' + entry.packages.join(', ') : 'No installed package uses this key';
    info.append(help);
    const revoke = document.createElement('button');
    revoke.textContent = 'Revoke';
    revoke.onclick = () => {
      if (confirm('Revoke this key? Packages signed with it become untrusted.')) send('keys:revoke:' + entry.key);
    };
    row.append(info, revoke);
    box.append(row);
  }
}

if (stored[0] === '1') send('pkg:startup');
if (stored[1] === '1') send('updates');

byId('checkUpdate').onclick = () => {
  byId('updateStatus').textContent = 'Checking for updates…';
  byId('getUpdate').hidden = true;
  send('updates');
};
byId('getUpdate').onclick = () => send('releases');
function updateChecked(data) {
  byId('getUpdate').hidden = true;
  if (data.error) {
    byId('updateStatus').textContent = `Update check failed: ${data.error}`;
  } else if (data.update) {
    byId('updateStatus').textContent = `Version ${data.latest} is available (you have ${data.current}).`;
    byId('getUpdate').hidden = false;
  } else {
    byId('updateStatus').textContent = `Velo ${data.current} is up to date.`;
  }
}

function filterPackages() {
  const q = byId('findPackage').value.trim().toLowerCase();
  for (const card of byId('list').children) card.hidden = !card.textContent.toLowerCase().includes(q);
}
byId('findPackage').oninput = filterPackages;
let lastState;
let profile = null;
function showLibrary(library, preset = null) {
  profile = preset;
  byId('layout').hidden = true;
  byId('layoutTab').setAttribute('aria-pressed', false);
  byId('group').value = '';
  byId('filter').value = '';
  byId('modified').setAttribute('aria-pressed', false);
  byId('profile').textContent = preset ? `Profile "${preset.name}" · choose the changes below` : '';
  byId('shellRows').replaceChildren();
  byId('personalize').hidden = library;
  for (const id of ['library', 'install', 'counter']) byId(id).hidden = !library;
  byId('desktopTab').setAttribute('aria-pressed', !library);
  byId('libraryTab').setAttribute('aria-pressed', library);
  send(library ? 'pkg:list' : 'shell:read');
}
byId('desktopTab').onclick = () => showLibrary(false);
byId('libraryTab').onclick = () => showLibrary(true);
byId('system').onclick = () => send('taskbar-settings');
byId('refresh').onclick = () => send('shell:read');
let shellTimer = null;
function shellControls(disabled) {
  for (const control of byId('shellRows').querySelectorAll('button,input')) control.disabled = disabled;
}
function shellRequest(action) {
  shellControls(true);
  byId('shellStatus').textContent = 'Applying…';
  clearTimeout(shellTimer);
  // Re-enable the panel and roll checkboxes back to the last known state
  // if the backend never answers instead of freezing forever.
  shellTimer = setTimeout(() => {
    if (lastState) shellChanged(lastState);
    else shellControls(false);
    byId('shellStatus').textContent = 'No response from Velo. Try Refresh.';
  }, 15000);
  send('shell:' + action);
}
function shellChanged(state) {
  clearTimeout(shellTimer);
  const rows = byId('shellRows');
  const pane = byId('personalize');
  const scroll = pane.scrollTop;
  const focused = document.activeElement?.dataset?.focus;
  rows.replaceChildren();
  lastState = state;
  const group = byId('group');
  const q = byId('filter').value.trim().toLowerCase();
  const changed = byId('modified').getAttribute('aria-pressed') === 'true';
  const keys = state.order.filter(key => state[key]);
  const groups = [...new Set(keys.map(key => state[key].group))];
  if (group.length === 1) for (const name of groups) group.add(new Option(name, name));
  byId('resetAll').disabled = !keys.some(key => state[key].backup);
  let previous;
  for (const key of keys) {
    const current = state[key];
    const {title, hint: description} = current;
    if (group.value && current.group !== group.value || changed && !current.backup ||
        ![title, description, current.group].join(' ').toLowerCase().includes(q)) continue;
    if (previous !== current.group) {
      previous = current.group;
      const heading = document.createElement('h2');
      heading.textContent = previous;
      rows.append(heading);
    }
    const label = document.createElement('label');
    label.textContent = title;
    const hint = document.createElement('small');
    hint.textContent = current.error ?? description;
    const input = document.createElement('input');
    input.type = 'checkbox';
    input.checked = !!current.on;
    input.disabled = !!current.error;
    input.dataset.focus = 'shell:' + key;
    input.onchange = () => shellRequest(`${key}:${input.checked ? 'on' : 'off'}`);
    label.append(hint, input);
    rows.append(label);
    const wanted = profile?.desktop[key];
    if (typeof wanted === 'boolean' && !current.error) {
      const apply = document.createElement('button');
      apply.textContent = wanted === current.on ? 'Matches the profile' :
        `From profile: turn ${wanted ? 'on' : 'off'}`;
      apply.disabled = wanted === current.on;
      apply.dataset.focus = 'profile:' + key;
      apply.onclick = () => shellRequest(`${key}:${wanted ? 'on' : 'off'}`);
      rows.append(apply);
    }
    if (current.backup) {
      const restore = document.createElement('button');
      restore.textContent = 'Restore original value';
      restore.dataset.focus = 'restore:' + key;
      restore.onclick = () => shellRequest(`${key}:restore`);
      rows.append(restore);
    }
  }
  byId('shellStatus').textContent = state.error || (rows.children.length ? '' : 'Nothing found');
  pane.scrollTop = scroll;
  if (focused) rows.querySelector(`[data-focus="${CSS.escape(focused)}"]`)?.focus();
}
function filterRows() { if (lastState) shellChanged(lastState); }
byId('group').onchange = byId('filter').oninput = filterRows;
byId('modified').onclick = event => {
  const btn = event.currentTarget;
  btn.setAttribute('aria-pressed', btn.getAttribute('aria-pressed') !== 'true');
  filterRows();
};
byId('resetAll').onclick = () => {
  if (confirm('Restore the original values of all Windows parameters, including those hidden by the filter?')) shellRequest('restore');
};
for (const btn of document.querySelectorAll('[data-open]')) btn.onclick = () => send(btn.dataset.open);
document.addEventListener('keydown', e => {
  if (options.open || risk.open || manager.hidden) return;
  if (e.key === 'Escape') byId('home').click();
  if (e.ctrlKey && e.code === 'KeyF') {
    e.preventDefault();
    byId(!byId('layout').hidden ? 'windows' : byId('library').hidden ? 'filter' : 'findPackage').focus();
  }
});
byId('layoutTab').onclick = () => {
  for (const id of ['library','personalize','install','counter']) byId(id).hidden = true;
  for (const id of ['desktopTab','libraryTab','layoutTab']) byId(id).setAttribute('aria-pressed', id === 'layoutTab');
  byId('layout').hidden = false;
  send('layout:list');
};
const windowsList = byId('windows');
for (const btn of document.querySelectorAll('[data-zone]')) {
  btn.onclick = () => send(`layout:${btn.dataset.zone}:${windowsList.value}`);
}
byId('snapshot').onclick = () => send('layout:save');
byId('restoreLayout').onclick = () => send('layout:restore');
byId('reloadWindows').onclick = () => send('layout:list');
function layoutChanged(data) {
  windowsList.replaceChildren();
  data.titles.forEach((title,i) => windowsList.add(new Option(title,i)));
  if (data.selected !== undefined) windowsList.selectedIndex = data.selected;
  for (const btn of document.querySelectorAll('[data-zone]')) btn.disabled = !data.titles.length;
  byId('restoreLayout').disabled = !data.saved;
  byId('layoutStatus').textContent = data.op === 'list' ? `Available windows: ${data.titles.length}` :
    data.count ? `Windows processed: ${data.count}` : 'No suitable windows or the action is unavailable.';
}