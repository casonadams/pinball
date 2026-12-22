// Test-only Chrome DevTools transport. check_web.py supplies a disposable profile.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, readFileSync } from 'node:fs';
import { extname, resolve, sep } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const [url, profile] = process.argv.slice(2);
assert.ok(profile && url.endsWith('/pinball/'), 'Run through tools/check_web.py');
const pipe = process.env.PINBALL_TEST_PIPE === '1';
const chromeApp = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const chrome = process.env.CHROME_BIN ?? (existsSync(chromeApp) ? chromeApp : 'google-chrome');
const flags = pipe ? [
    '--single-process', '--disable-gpu', '--disable-software-rasterizer',
    '--disable-background-networking',
] : [];
const child = spawn(chrome, [
    '--headless', '--no-first-run', '--no-default-browser-check', ...flags,
    ...(process.argv.at(-1).endsWith('touch') ? [] : [
        '--blink-settings=primaryPointerType=4,availablePointerTypes=4,primaryHoverType=2,availableHoverTypes=2',
    ]),
    '--remote-debugging-pipe', `--user-data-dir=${profile}`, 'about:blank',
], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });

let sequence = 0;
let buffer = '';
const pending = new Map();
const requests = new Set();

function rejectPending(error) {
    for (const { reject } of pending.values()) reject(error);
    pending.clear();
}

child.on('error', rejectPending);
child.on('exit', (code) => rejectPending(new Error(`Chrome exited (${code})`)));
child.stdio[3].on('error', rejectPending);
child.stdio[4].setEncoding('utf8').on('data', (chunk) => {
    buffer += chunk;
    for (let end; (end = buffer.indexOf('\0')) !== -1;) {
        const { id, result, error, method, params, sessionId } = JSON.parse(buffer.slice(0, end));
        buffer = buffer.slice(end + 1);
        if (method === 'Network.requestWillBeSent') requests.add(params.request.url);
        if (method === 'Fetch.requestPaused') serveFile(sessionId, params).catch(rejectPending);
        if (!pending.has(id)) continue;
        const { resolve, reject } = pending.get(id);
        pending.delete(id);
        if (error) reject(new Error(`${method} failed · ${error.message}`));
        else resolve(result);
    }
});

async function send(method, params = {}, sessionId) {
    const id = ++sequence;
    const result = new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
    child.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    const timeout = setTimeout(() => pending.get(id)?.reject(new Error(`${method} timed out`)), 15000);
    try { return await result; }
    finally { clearTimeout(timeout); pending.delete(id); }
}

// Optional transport for machines that cannot bind a loopback socket.
async function serveFile(session, { request, requestId }) {
    const root = resolve('dist/Pinball');
    const name = new URL(request.url).pathname.slice('/pinball/'.length);
    const file = resolve(root, decodeURIComponent(name) || 'index.html');
    if (!request.url.startsWith(url) || !file.startsWith(root + sep) || !existsSync(file)) {
        return send('Fetch.failRequest', { requestId, errorReason: 'FileNotFound' }, session);
    }
    const type = {
        '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm',
        '.css': 'text/css', '.png': 'image/png', '.webmanifest': 'application/manifest+json',
    }[extname(file)] ?? 'application/octet-stream';
    return send('Fetch.fulfillRequest', {
        requestId, responseCode: 200, responseHeaders: [{ name: 'Content-Type', value: type }],
        body: readFileSync(file).toString('base64'),
    }, session);
}

export async function closeBrowser() {
    if (child.exitCode !== null || child.signalCode || !child.pid) return;
    const exited = once(child, 'exit', { signal: AbortSignal.timeout(5000) });
    child.kill();
    try { await exited; }
    catch { child.kill('SIGKILL'); }
}

export function checkRequests() {
    for (const request of requests) {
        const parsed = new URL(request);
        if (parsed.protocol === 'blob:' || parsed.protocol === 'data:') continue;
        assert.ok(request.startsWith(url), `Out-of-scope request ${request}`);
    }
}

export async function newPage({ width = 1280, height = 720, mobile = false } = {}) {
    const { targetId } = await send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
    const page = (method, params) => send(method, params, sessionId);
    page.close = () => send('Target.closeTarget', { targetId });
    page.size = (width, height) => page('Emulation.setDeviceMetricsOverride', {
        width, height, deviceScaleFactor: 1, mobile,
    });
    page.evaluate = async (expression) => {
        const { result, exceptionDetails } = await page('Runtime.evaluate', {
            expression, awaitPromise: true, returnByValue: true,
        });
        assert.ok(!exceptionDetails, exceptionDetails?.exception?.description ?? expression);
        return result.value;
    };
    page.text = () => page.evaluate("document.body?.innerText ?? document.location.href");
    page.wait = async (expression) => {
        const until = Date.now() + 8500;
        do {
            if (await page.evaluate(`Boolean(${expression})`)) return;
            await delay(30);
        } while (Date.now() < until);
        assert.fail(`Timed out waiting for ${expression}\n${await page.text()}`);
    };
    page.shows = (pattern) => page.wait(`${pattern}.test(document.body.innerText)`);
    page.load = async () => {
        const result = await page('Page.navigate', { url });
        assert.ok(!result.errorText, result.errorText);
        await page.wait("document.querySelector('canvas') && document.body.innerText.includes('Ball 1/3')");
    };
    await page('Network.enable');
    await page('Page.enable');
    if (pipe) await page('Fetch.enable', { patterns: [{ urlPattern: 'http*' }] });
    if (mobile) {
        await page('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
        await page('Emulation.setUserAgentOverride', {
            userAgent: 'Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/151.0.0.0 Mobile Safari/537.36',
            platform: 'Android',
        });
    }
    await page.size(width, height);
    return page;
}
