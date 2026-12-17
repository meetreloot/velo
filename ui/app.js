const LOGO = 'data:image/png;base64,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';
for (const img of document.querySelectorAll('img.logo')) img.src = LOGO;
const byId = id => document.getElementById(id);
const send = action => window.ipc.postMessage(action);

document.querySelector('header').onmousedown = event => {
  if (event.target.closest('button')) return;
  if (event.detail === 2) return send("max");
  if (event.button === 0 && !event.target.closest('button')) send('drag');
};
const panel = byId('preferences');
// Core option toggles live only in the Extensions tab; other tabs must not
// shift these indices (the settings bits depend on them).
const inputs = [...byId('extensions').querySelectorAll('label input')];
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
  const headings = byId('extensions').querySelectorAll('h2');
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
let lastSent = null;
byId('save').onclick = () => {
  pending = lastSent = bits();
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
  // A late answer after the watchdog must not corrupt the stored bits.
  if (ok && lastSent !== null) { stored = lastSent; if (stored[0] === "0") results.clear(); }
  lastSent = null;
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
    input.onchange = () => {
      // Optimistic preview: show the pending value until Windows confirms it.
      renderPreview({...state, [key]: {...current, on: input.checked}});
      shellRequest(`${key}:${input.checked ? 'on' : 'off'}`);
    };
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
  renderPreview(state);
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
// --- Desktop preview -------------------------------------------------------
byId('previewToggle').onclick = event => {
  const btn = event.currentTarget;
  const on = btn.getAttribute('aria-pressed') !== 'true';
  btn.setAttribute('aria-pressed', on);
  byId('preview').hidden = !on;
  if (on) renderPreview(lastState);
};
function renderPreview(state) {
  if (!state || byId('preview').hidden) return;
  const on = key => !!state[key]?.on;
  const bar = byId('pvTaskbar');
  bar.classList.toggle('light', !on('dark'));
  bar.classList.toggle('center', !on('left'));
  bar.classList.toggle('glass', on('glass'));
  bar.classList.toggle('autohide', on('hide'));
  bar.classList.toggle('labeled', on('labels'));
  byId('pvSearch').hidden = !on('search');
  byId('pvTaskview').hidden = !on('tasks');
  byId('pvSeconds').hidden = !on('seconds');
  byId('pvIcons').hidden = !on('icons');
}

// --- App themes ------------------------------------------------------------
// Built-in palettes mirror src/theme.rs.
const BUILTIN_THEMES = [
  {name:'Dark', bg:'#202020', surface:'#1c1c1c', text:'#ffffff', muted:'#9e9e9e', accent:'#4cc2ff'},
  {name:'Light', bg:'#f3f3f3', surface:'#fbfbfb', text:'#1a1a1a', muted:'#5d5d5d', accent:'#0067c0'},
  {name:'Midnight', bg:'#0d1117', surface:'#161b22', text:'#e6edf3', muted:'#8b949e', accent:'#58a6ff'},
];
const THEME_FIELDS = [['bg','Background'],['surface','Panels'],['text','Text'],['muted','Secondary text'],['accent','Accent']];
const THEME_LIMIT = 32;
let themeStore = JSON.parse('{{THEME}}');
let persistedThemes = JSON.parse(JSON.stringify(themeStore));
let editingTheme = null; // original name of the theme being edited, '' for new
const themeEditor = byId('themeEditor');
const allThemes = () => [...BUILTIN_THEMES, ...themeStore.custom];
const findTheme = name => allThemes().find(t => t.name === name) ?? BUILTIN_THEMES[0];
const isBuiltin = name => BUILTIN_THEMES.some(t => t.name === name);
function lightColor(hex) {
  const channel = i => {
    const v = parseInt(hex.slice(i, i + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5) > 0.4;
}
function applyTheme(theme) {
  const style = document.documentElement.style;
  for (const [key] of THEME_FIELDS) style.setProperty('--' + key, theme[key]);
  style.setProperty('--accent-text', lightColor(theme.accent) ? '#000000' : '#ffffff');
  style.colorScheme = lightColor(theme.bg) ? 'light' : 'dark';
}
function persistThemes() {
  send('theme:save:' + JSON.stringify(themeStore));
}
function themeSaved(ok) {
  if (ok) {
    persistedThemes = JSON.parse(JSON.stringify(themeStore));
    byId('themeStatus').textContent = 'Theme saved';
  } else {
    themeStore = JSON.parse(JSON.stringify(persistedThemes));
    applyTheme(findTheme(themeStore.active));
    renderThemes();
    byId('themeStatus').textContent = 'Failed to save the theme';
  }
}
function themeChanged(data) {
  if (typeof data === 'string') {
    byId('themeStatus').textContent = data;
    return;
  }
  themeStore = data;
  persistedThemes = JSON.parse(JSON.stringify(data));
  applyTheme(findTheme(themeStore.active));
  renderThemes();
  byId('themeStatus').textContent = 'Theme imported and applied';
}
function themeExported(ok) {
  byId('themeStatus').textContent = ok ? 'Theme exported' : 'Failed to export the theme';
}
function renderThemes() {
  const box = byId('themes');
  box.replaceChildren();
  for (const theme of allThemes()) {
    const card = document.createElement('div');
    card.className = 'card' + (theme.name === themeStore.active ? ' active' : '');
    const title = document.createElement('strong');
    title.textContent = theme.name + (isBuiltin(theme.name) ? ' · built-in' : '');
    const swatches = document.createElement('div');
    swatches.className = 'swatches';
    for (const [key, label] of THEME_FIELDS) {
      const chip = document.createElement('span');
      chip.style.background = theme[key];
      chip.title = label + ' ' + theme[key];
      swatches.append(chip);
    }
    const actions = document.createElement('div');
    actions.className = 'actions';
    const apply = document.createElement('button');
    apply.textContent = theme.name === themeStore.active ? 'Active' : 'Apply';
    apply.disabled = theme.name === themeStore.active;
    apply.onclick = () => {
      themeStore.active = theme.name;
      applyTheme(theme);
      renderThemes();
      persistThemes();
    };
    actions.append(apply);
    if (!isBuiltin(theme.name)) {
      const edit = document.createElement('button');
      edit.textContent = 'Edit';
      edit.onclick = () => openThemeEditor(theme);
      actions.append(edit);
    }
    const exportBtn = document.createElement('button');
    exportBtn.textContent = 'Export';
    exportBtn.onclick = () => send('theme:export:' + theme.name);
    actions.append(exportBtn);
    card.append(title, swatches, actions);
    box.append(card);
  }
}
const themeColorInputs = THEME_FIELDS.map(([key, label]) => {
  const row = document.createElement('label');
  row.className = 'card';
  row.textContent = label;
  const input = document.createElement('input');
  input.type = 'color';
  input.oninput = () => applyTheme(themeDraft());
  row.append(input);
  byId('themeColors').append(row);
  return [key, input];
});
function themeDraft() {
  return {
    name: byId('themeName').value.trim(),
    ...Object.fromEntries(themeColorInputs.map(([key, input]) => [key, input.value])),
  };
}
function openThemeEditor(theme) {
  editingTheme = theme ? theme.name : '';
  const source = theme ?? {...findTheme(themeStore.active), name: ''};
  byId('themeTitle').textContent = theme ? 'Edit theme' : 'New theme';
  byId('themeDelete').hidden = !theme;
  byId('themeName').value = source.name;
  byId('themeError').textContent = '';
  for (const [key, input] of themeColorInputs) input.value = source[key];
  applyTheme(source);
  themeEditor.showModal();
}
function closeThemeEditor() {
  themeEditor.close();
  applyTheme(findTheme(themeStore.active));
}
byId('newTheme').onclick = () => openThemeEditor(null);
byId('importTheme').onclick = () => send('theme:import');
byId('themeCancel').onclick = closeThemeEditor;
// Native Escape closes the dialog too; restore the saved theme in that case.
themeEditor.addEventListener('cancel', () => applyTheme(findTheme(themeStore.active)));
byId('themeSave').onclick = () => {
  const draft = themeDraft();
  const error = byId('themeError');
  if (!draft.name || draft.name.length > 40) {
    error.textContent = 'Enter a name of 1–40 characters.';
    return;
  }
  if (isBuiltin(draft.name)) {
    error.textContent = 'This name is reserved for a built-in theme.';
    return;
  }
  if (themeStore.custom.some(t => t.name === draft.name && t.name !== editingTheme)) {
    error.textContent = 'A theme with this name already exists.';
    return;
  }
  const index = themeStore.custom.findIndex(t => t.name === editingTheme);
  if (index === -1 && themeStore.custom.length >= THEME_LIMIT) {
    error.textContent = `Theme limit reached (${THEME_LIMIT}); delete a theme first.`;
    return;
  }
  if (index === -1) themeStore.custom.push(draft);
  else themeStore.custom[index] = draft;
  themeStore.active = draft.name;
  applyTheme(draft);
  renderThemes();
  persistThemes();
  themeEditor.close();
};
byId('themeDelete').onclick = () => {
  if (!confirm(`Delete theme "${editingTheme}"?`)) return;
  themeStore.custom = themeStore.custom.filter(t => t.name !== editingTheme);
  if (themeStore.active === editingTheme) themeStore.active = 'Dark';
  closeThemeEditor();
  renderThemes();
  persistThemes();
};
renderThemes();
