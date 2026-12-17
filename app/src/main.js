import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// `?mock=1` renders the app against fixed data, the same convention the other
// desktop apps use. It is what the docs GIFs are recorded from, and what the UI
// smoke test drives, without a native window.
const MOCK = new URLSearchParams(location.search).has('mock');

const MOCK_STEPS = [
  { tool: 'bc_status', ok: true, summary: 'products / add' },
  { tool: 'bc_open', ok: true, summary: 'opened products' },
  { tool: 'bc_page', ok: true, summary: 'products: 42 elements' },
  { tool: 'bc_type', ok: true, summary: 'typed into "Filter by Keyword"' },
  { tool: 'bc_click', ok: true, summary: 'clicked button "Filter"' },
  { tool: 'bc_query', ok: true, summary: '13 rows for table tbody tr' },
  { tool: 'bc_next_page', ok: false, summary: 'turned: false, no next control on this page' },
];

const mockInvoke = async (name, args = {}) => {
  if (name === 'boot') {
    return {
      store: 'https://store-g2h5i5tjyh.mybigcommerce.com',
      status: '{ "connected": true, "section": "products" }',
      tools: 18,
      model: { serverBinary: true, model: true, serverRuns: true, endpoint: 'http://127.0.0.1:8081/v1' },
      live: mockLive(),
    };
  }
  if (name === 'live_state') return mockLive();
  if (name === 'model_status') return { serverBinary: true, model: true, serverRuns: true, endpoint: 'http://127.0.0.1:8081/v1' };
  if (name === 'agent_message') {
    return {
      reply: 'Filtered the products list to items with "sample" in the name and read the result: 13 rows came back. The pager has no next control, so that is the whole list.',
      summary: '6 actions, 1 failed',
      steps: MOCK_STEPS,
      live: mockLive(),
    };
  }
  if (name === 'update_check') return { app: { current: '0.1.0', latest: null }, model: { present: true } };
  if (name === 'model_start') return { ok: true, message: 'already running', status: {} };
  if (name === 'deps_status') {
    return {
      platform: 'macos-aarch64',
      deps: [
        { name: 'manager', ok: true, detail: '~/Library/Application Support/bigcommerce-manager/bigcommerce-manager' },
        { name: 'chrome', ok: true, detail: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' },
        { name: 'llama-server', ok: true, detail: '/opt/homebrew/bin/llama-server' },
        { name: 'model', ok: false, detail: 'download the GGUF' },
      ],
    };
  }
  return {};
};

const mockLive = () => ({
  run: '2026-12-17-182600-run',
  frame: '/mock-frame.jpg',
  steps: MOCK_STEPS,
  counts: { events: MOCK_STEPS.length, failed: 1 },
});

const invoke = MOCK ? mockInvoke : tauriInvoke;

const $ = (id) => document.getElementById(id);
const el = (tag, cls, text) => {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
};

const state = { steps: [], busy: false };

function renderSteps(steps) {
  const list = $('steps');
  list.replaceChildren();
  const tail = steps.slice(-80).reverse();
  for (const step of tail) {
    const li = el('li', step.ok === false ? 'bad' : '');
    li.append(el('span', 'tool', step.tool || step.action));
    const what = step.summary || step.args?.text || step.args?.path || step.args?.selector || step.label || '';
    li.append(el('span', 'what', String(what)));
    list.append(li);
  }
  const failed = steps.filter((s) => s.ok === false).length;
  $('counts').textContent = steps.length ? `${steps.length} actions, ${failed} failed` : '';
}

function renderLive(live) {
  if (!live) return;
  $('run').textContent = live.run ? live.run.replace(/^.*-/, '') : 'no run yet';
  if (live.frame) {
    $('frame').src = live.frame;
    $('frame').classList.add('on');
  }
  if (live.steps) {
    state.steps = live.steps;
    renderSteps(live.steps);
  }
}

function say(who, text) {
  const wrap = el('div', `msg ${who}`);
  wrap.append(el('div', 'who', who === 'user' ? 'You' : 'Agent'));
  wrap.append(el('div', 'body', text));
  $('messages').append(wrap);
  $('messages').scrollTop = $('messages').scrollHeight;
  return wrap;
}

async function refresh() {
  try {
    renderLive(await invoke('live_state'));
  } catch (error) {
    console.error(error);
  }
}

async function boot() {
  try {
    const info = await invoke('boot', { settings: {} });
    $('store').textContent = info.store ? info.store.replace('https://', '') : 'no store configured';
    $('bridge').textContent = info.status && info.status.includes('"connected": true') ? 'bridge up' : 'bridge down';
    $('bridge').classList.toggle('ready', Boolean(info.status && info.status.includes('"connected": true')));
    renderLive(info.live);
    renderModel(info.model);
    invoke('deps_status').then(renderDeps).catch(() => {});
    say('agent', 'Connected to the manager. Ask me to do something in the control panel, and I will show every action it takes on the left and in the live view.');
  } catch (error) {
    say('agent', `Could not start the manager: ${error}`);
  }
}

function renderModel(status) {
  const list = $('model-status');
  list.replaceChildren();
  const rows = [
    ['server binary', status.serverBinary ? 'installed' : 'missing'],
    ['model file', status.model ? 'present' : 'missing'],
    ['server', status.serverRuns ? 'running' : 'stopped'],
    ['endpoint', status.endpoint],
  ];
  for (const [k, v] of rows) {
    list.append(el('dt', '', k));
    list.append(el('dd', '', v));
  }
  $('start-model').disabled = !(status.serverBinary && status.model);
}

async function send(event) {
  event.preventDefault();
  if (state.busy) return;
  const input = $('input');
  const text = input.value.trim();
  if (!text) return;
  input.value = '';
  say('user', text);
  const bubble = say('agent', 'Working…');
  const body = bubble.querySelector('.body');
  state.busy = true;
  $('send').disabled = true;
  try {
    const result = await invoke('agent_message', { text });
    body.textContent = result.reply || '(no reply)';
    $('chat-summary').textContent = result.summary || '';
    renderLive(result.live);
  } catch (error) {
    body.textContent = `That failed: ${error}`;
  } finally {
    state.busy = false;
    $('send').disabled = false;
    input.focus();
  }
}

$('composer').addEventListener('submit', send);
$('input').addEventListener('keydown', (event) => {
  if (event.key === 'Enter' && !event.shiftKey) {
    event.preventDefault();
    $('composer').requestSubmit();
  }
});

function renderDeps(status) {
  const list = $('deps');
  list.replaceChildren();
  for (const dep of status.deps || []) {
    const li = el('li', dep.ok ? 'dep ok' : 'dep');
    li.append(el('span', 'dep-name', dep.name));
    li.append(el('span', 'dep-detail', dep.detail));
    const button = el('button', dep.ok ? '' : 'primary', dep.ok ? 'installed' : 'install');
    button.disabled = dep.ok;
    button.onclick = async () => {
      $('setup-log').textContent = `installing ${dep.name}…`;
      const result = await invoke('deps_install', { kind: dep.name });
      $('setup-log').textContent = result.message || '';
      if (result.url) invoke('open_path', { path: result.url });
      renderDeps(await invoke('deps_status'));
    };
    li.append(button);
    list.append(li);
  }
  $('setup-btn').classList.toggle('ready', (status.deps || []).every((d) => d.ok));
}

$('setup-btn').addEventListener('click', async () => {
  renderDeps(await invoke('deps_status'));
  $('setup').showModal();
});

$('model-btn').addEventListener('click', async () => {
  renderModel(await invoke('model_status'));
  $('model').showModal();
});
$('start-model').addEventListener('click', async () => {
  const result = await invoke('model_start');
  $('model-log').textContent = result.message;
  renderModel(result.status);
});
$('dl-server').addEventListener('click', async () => {
  $('model-log').textContent = 'downloading llama-server…';
  const status = await invoke('model_download', { kind: 'server' });
  renderModel(status);
  $('model-log').textContent = 'llama-server installed. Unzip it into the app data directory if it arrived as an archive.';
});
$('dl-model').addEventListener('click', async () => {
  $('model-log').textContent = 'downloading the model…';
  const status = await invoke('model_download', { kind: 'model' });
  renderModel(status);
  $('model-log').textContent = 'model ready. Press Start.';
});

$('check-updates').addEventListener('click', async () => {
  const line = $('update-line');
  line.textContent = 'checking…';
  try {
    const info = await invoke('update_check');
    const app = info.app || {};
    const model = info.model || {};
    const appLine = app.latest
      ? (app.updateAvailable ? `app ${app.current} → ${app.latest} available` : `app ${app.current} is current`)
      : `app ${app.current} (no release published yet)`;
    line.textContent = `${appLine}. model ${model.present ? 'present' : 'missing'}.`;
    if (app.url) {
      const link = document.createElement('a');
      link.href = '#';
      link.textContent = ' open release';
      link.onclick = (e) => { e.preventDefault(); invoke('open_path', { path: app.url }); };
      line.append(link);
    }
  } catch (error) {
    line.textContent = `update check failed: ${error}`;
  }
});

listen('model:progress', (event) => {
  const { seen, total } = event.payload;
  const bar = $('progress');
  bar.hidden = false;
  bar.value = total ? Math.round((seen / total) * 100) : 0;
});

boot();
setInterval(refresh, 1500);
