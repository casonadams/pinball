// Diagnostic for the packaged app. RAF intervals and canvas reads are headless
// proxies. Physical screen and touch latency still need device measurements.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { newPage } from './chrome.mjs';
import { click, expectBats, liveCanvas, point, press, tableScale, tap, touch } from './play.mjs';

const observe = `(() => {
    const times = [], presses = [], waiting = new Map();
    const start = performance.now();
    let last = 0, ongoing = 0;
    // Find the lower edge of the colored rubber near each tip. Exclude
    // the dark shadow, which can still cover the resting position in motion.
    const edge = x => {
        const canvas = ${liveCanvas};
        const { width, height } = canvas.getBoundingClientRect();
        const scale = (${tableScale})(width, height);
        const ctx = canvas.getContext('2d');
        const sx = (width / 2 + (x - 150) * scale) * canvas.width / width;
        const sy = (height / 2 + (435 - 255) * scale) * canvas.height / height;
        const rows = Math.ceil(33 * scale * canvas.height / height);
        const pixels = ctx.getImageData(sx - 2, sy, 5, rows).data;
        const edges = [];
        for (let j = 0; j < 5; j++) {
            let y = rows;
            while (--y >= 0) {
                const i = (5 * y + j) * 4;
                if (pixels[i + 1] > 110 && pixels[i + 3] > 210) break;
            }
            edges.push(y);
        }
        return edges.sort((a, b) => a - b)[2];
    };
    const sample = t => {
        if (last) times.push(t - last);
        last = t;
        if (document.body.innerText.includes('Ball in play')) ongoing++;
        for (const [x, input] of waiting.entries()) {
            input.frames++;
            if (edge(x) <= input.edge - 2) {
                presses.push({ frames: input.frames, ms: performance.now() - input.t });
                waiting.delete(x);
            }
        }
        if (t - start < 60000) requestAnimationFrame(sample);
        else window.timing = { times, presses, ongoing, missed: waiting.size };
    };
    const mark = x => {
        const t = performance.now();
        if (t - start >= 59940) return;
        const rest = edge(x);
        if (rest > 0) waiting.set(x, { t, edge: rest, frames: 0 });
    };
    window.addEventListener('keydown', event => {
        const x = { KeyZ: 130, Slash: 170 }[event.code];
        if (x) mark(x);
    }, true);
    window.addEventListener('pointerdown', event => {
        if (event.pointerType !== 'touch' || event.clientY < innerHeight - 70) return;
        if (event.clientX < innerWidth / 3) mark(130);
        if (event.clientX > 2 * innerWidth / 3) mark(170);
    }, true);
    requestAnimationFrame(sample);
})()`;

function percentile(values, fraction) {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.ceil(fraction * sorted.length) - 1];
}

async function hold(page, mobile, code, ms) {
    if (!mobile) return press(page, code, ms);
    const label = { KeyZ: 'Left flipper', Slash: 'Right flipper', Space: 'Hold to launch' }[code];
    await touch(page, 'touchStart', await point(page, label));
    await delay(ms);
    await touch(page, 'touchEnd');
}

export async function measure(mobile) {
    const width = mobile ? 390 : 1280, height = mobile ? 844 : 720;
    const page = await newPage({ mobile, width, height });
    await page.load();
    await expectBats(page, 'dd');
    console.log(await page.evaluate('navigator.userAgent'));
    await hold(page, mobile, 'Space', 420);
    await page.shows(/Ball in play/);
    await page.evaluate(observe);
    let i = 0;
    for (const end = Date.now() + 68000; Date.now() < end;) {
        if (await page.evaluate('!!window.timing')) break;
        const state = await page.text();
        if (state.includes('Game over')) await (mobile ? tap : click)(page, 'New game');
        else if (/Hold .*launch/.test(state)) await hold(page, mobile, 'Space', [60, 332, 625][i % 3]);
        else await hold(page, mobile, i % 2 ? 'KeyZ' : 'Slash', 120);
        await delay(170);
        i++;
    }
    const { times, presses, ongoing, missed } = await page.evaluate('window.timing');
    assert.ok(presses.length > 80 && times.length > 1000 && ongoing / times.length > 0.8);
    const p95 = percentile(times, 0.95);
    const frames = presses.map(press => press.frames);
    const elapsed = presses.map(press => press.ms);
    console.log(`${width}×${height} · 60 seconds · ${times.length} intervals · ${(100 * ongoing / times.length).toFixed(1)}% active`);
    console.log(`Frame interval p95 ${p95.toFixed(2)} ms · maximum ${Math.max(...times).toFixed(2)} ms`);
    console.log(`${presses.length} ${mobile ? 'touches' : 'key presses'} · first flipper motion at p95 ${percentile(elapsed, 0.95).toFixed(2)} ms · p95 ${percentile(frames, 0.95)} frames · maximum ${Math.max(...frames)} frames · ${missed} pending`);
    assert.equal(missed, 0);
    assert.ok(p95 <= 20, 'Frame pacing exceeded 20 ms at p95');
    assert.ok(Math.max(...frames) <= 2, 'Flipper response exceeded two sampled frames');
    await page.close();
}
