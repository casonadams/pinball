// Player-facing checks shared by the packaged game tests.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';

const keys = {
    Escape: ['Escape', 27], Space: [' ', 32], Tab: ['Tab', 9], Enter: ['Enter', 13],
    KeyZ: ['z', 90], KeyA: ['a', 65], KeyX: ['x', 88], Slash: ['/', 191],
    ArrowUp: ['ArrowUp', 38], Period: ['.', 190],
};

export function key(page, code, type, autoRepeat = false) {
    const [key, windowsVirtualKeyCode] = keys[code];
    return page('Input.dispatchKeyEvent', { type, code, key, windowsVirtualKeyCode, autoRepeat });
}

export async function press(page, code, ms = 0) {
    await key(page, code, 'rawKeyDown');
    if (ms > 0) await delay(ms);
    await key(page, code, 'keyUp');
}

export const buttons = `[...document.querySelectorAll('button,[role=button]')].map(element => {
    const r = element.getBoundingClientRect();
    const label = (element.ariaLabel || element.innerText).trim().replace(/\\s+/g, ' ');
    return { label, x: r.x + r.width / 2, y: r.y + r.height / 2, width: r.width, height: r.height };
})`;

export async function point(page, label, id = 1) {
    const list = await page.evaluate(buttons);
    const hit = list.find(button => button.label === label);
    assert.ok(hit, `Missing “${label}” in ${list.map(b => b.label).join(', ')}`);
    return { x: hit.x, y: hit.y, id };
}

export async function click(page, label) {
    const { x, y } = await point(page, label);
    for (const type of ['mousePressed', 'mouseReleased']) {
        await page('Input.dispatchMouseEvent', { x, y, type, button: 'left', clickCount: 1 });
    }
}

export const touch = (page, type, ...touchPoints) =>
    page('Input.dispatchTouchEvent', { type, touchPoints });

export async function tap(page, label) {
    await touch(page, 'touchStart', await point(page, label));
    await touch(page, 'touchEnd');
}

const tableCanvases = `[...document.querySelectorAll('canvas')]
    .filter(c => c.getBoundingClientRect().height > 200)`;
export const liveCanvas = `${tableCanvases}.at(-1)`;

// CSS pixels per table unit, including the cabinet bevel.
export function tableScale(width, height) {
    return Math.min(width / 474, height / 614);
}

// The moving layer is transparent outside the ball, arms and effects.
// Probe the visible table in game coordinates, independent of pixel density.
const painted = (check, layer = liveCanvas) => `(() => {
    const canvas = ${layer};
    if (!canvas) return '';
    const { width, height } = canvas.getBoundingClientRect();
    const scale = (${tableScale})(width, height);
    const ctx = canvas.getContext('2d');
    const sx = scale * canvas.width / width, sy = scale * canvas.height / height;
    const pixels = (x, y, w = 0, h = 0) => ctx.getImageData(
        canvas.width / 2 + (x - 205) * sx, canvas.height / 2 + (y - 300) * sy,
        Math.max(1, w * sx), Math.max(1, h * sy)
    ).data;
    const ink = (...box) => {
        const data = pixels(...box);
        for (let i = 3; i < data.length; i += 4) if (data[i] > 160) return true;
        return false;
    };
    return ${check};
})()`;

export const plunger = painted('ink(394, 566)');
// Just above each raised arm, where the center of a settled ball rests.
export const ballAtHinge = painted("[121, 263].map(x => Number(ink(x - 3, 503, 6, 6))).join('')");
export const aboveFlippers = painted('ink(125, 359, 157, 87)');
// The moving ring at the top of the green exit, above the static rim.
export const greenExit = painted('ink(59, 190, 10, 6)');

// Sample the approach glow, the solid face of the rotating blade, and
// the old strip. Only the useful shot should pulse during a catch.
export const cueLights = painted(`(() => {
    function light(x, y, w, h, green = false) {
        const data = pixels(x, y, w, h);
        let brightest = 0;
        for (let i = 0; i < data.length; i += 4) {
            const [r, g, b, alpha] = data.subarray(i, i + 4);
            if (green ? g > 195 && g > b + 25 && g > r + 60 : r > 205 && g > 145 && b < 155) {
                brightest = Math.max(brightest, alpha);
            }
        }
        return brightest;
    }
    const face = pixels(233, 77, 21, 19);
    let green = 0;
    for (let i = 0; i < face.length; i += 4) {
        const [r, g, b, a] = face.subarray(i, i + 4);
        // The unlit blade shades to #0cad87. Ignore the translucent
        // guide underneath it, but count both ends of its gradient.
        if (a >= 245 && g > 165 && g > b + 25 && g > r + 20) green++;
    }
    return {
        face: green / (sx * sy),
        strip: light(58, 242, 65, 15, true),
        fuel: light(189, 288, 8, 8, true),
        ramp: light(189, 288, 8, 8),
        orbit: light(79, 269, 8, 8),
    };
})()`);

const goldOn = (layer, test) => painted(`(() => {
    const gold = (...box) => {
        const data = pixels(...box);
        for (let i = 0; i < data.length; i += 4) {
            if (data[i] > 220 && data[i + 1] > 174 && data[i + 2] < 160 && data[i + 3] > 140) return true;
        }
        return false;
    };
    return ${test};
})()`, layer);

// Look for the two different paths across the open field, the flipper
// label and each third of the progress bar below the flippers.
export const missionLights = goldOn(`${tableCanvases}.at(-2)`, `({
    ramp: gold(188, 353, 41, 78),
    orbit: gold(107, 350, 61, 74),
    label: gold(240, 460, 82, 22),
    progress: [110, 164, 214].filter(x => gold(x, 578, 12, 4)).length,
})`);

// After release the ring should move with the tip of the lowered right arm.
export const orbitRing = goldOn(liveCanvas, 'gold(204, 534, 16, 14)');
export const catchLights = goldOn(liveCanvas,
    "[114, 256].map(x => Number(gold(x, 534, 16, 13))).join('')");

export const flipperPixels = painted(`[155, 229].map(x => {
    const up = ink(x, 506.6), down = ink(x, 533.4);
    return up === down ? '?' : up ? 'u' : 'd';
}).join('')`);

// The brief chevrons moving across the left, top and right rails.
export const nudgePixels = painted(`[
    ink(-19, 292, 20, 16), ink(197, 0, 16, 19), ink(410, 292, 20, 16)
].map(Number).join('')`);

// Keep probes off the hinges, lit switch bars and score labels.
export const upperPlay = {
    bend: painted('ink(363, 70, 18, 25)'),
    exit: painted('ink(277, 30, 32, 16)'),
    lowRed: painted('ink(322, 121, 12, 12)'),
    lowTip: painted('ink(319, 128, 15, 12)'),
    highRed: painted('ink(322, 74, 14, 11)'),
    middleRed: painted('ink(324, 89, 14, 13)'),
};

// The ball is above the lowered rubber at each mark. Check the visible
// ball across a frame of travel, including on a 1x narrow display.
export const shotMarks = {
    ramp: painted('ink(221, 515, 12, 8)'),
    leftRamp: painted('ink(151, 515, 12, 8)'),
    orbit: painted('ink(202, 523, 12, 8)'),
    hyper: painted('ink(170, 523, 12, 8)'),
};

// Flip as the ball approaches the tip on a moving return from pocket 1.
// At the very end of the rubber a frame of input delay can miss the shot.
export const leftTip = painted('ink(169, 524)');

export const expectBats = (page, state) => page.wait(`${flipperPixels} === '${state}'`);
export const charging = /Charge [1-9]\d*%/;
export const buildId = /^Build (?:[0-9a-f]{7,}\+?|v\d+\.\d+\.\d+)$/m;
export const scored = /SCORE\s+(?:×\d+\s+)?[1-9]\d{0,2}(?:,\d{3})*(?=\s|$)/;
export const fresh = /SCORE\s+(?:×\d+\s+)?0\s+[\s\S]*?Ball 1\/3/;

export async function checkCatchAndFlip(page, mobile) {
    const pad = mobile && await point(page, 'Right flipper');
    const raise = () => mobile ? touch(page, 'touchStart', pad) : key(page, 'Slash', 'rawKeyDown');
    const lower = () => mobile ? touch(page, 'touchEnd') : key(page, 'Slash', 'keyUp');
    if (mobile) await tap(page, 'Hold to launch');
    else await press(page, 'Space');
    await page.shows(/Ball in play/);
    await raise();
    await expectBats(page, 'du');

    // A weak launch returns to the right flipper. Watch the ball settle at
    // the hinge, roll along the lowered face, then climb above both bats.
    const caught = painted('ink(263, 506)');
    await page.wait(caught);
    await delay(1000);
    assert.ok(await page.evaluate(caught), 'Held flipper did not keep the catch');
    await lower();
    await expectBats(page, 'dd');
    await page.wait(painted('ink(234, 516)'));
    await raise();
    await page.wait(aboveFlippers);
    await lower();
    await page.load();
    await expectBats(page, 'dd');
    console.log(`${mobile ? 'Touch' : 'Keyboard'} catch, release, roll and timed return passed`);
}

export async function offlineGame(page, mobile) {
    // A changing mission or award below the score must not move it.
    const scorePosition = `(() => {
        const label = [...document.querySelectorAll('body *')].find(el => el.innerText?.trim() === 'SCORE');
        const { x, y } = label.getBoundingClientRect();
        return [x, y];
    })()`;
    const initial = await page.evaluate(scorePosition);
    await page('Network.setBlockedURLs', { urls: ['http://*', 'https://*'] });
    await page('Network.overrideNetworkState', {
        offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1,
    });
    assert.equal(await page.evaluate('navigator.onLine'), false);
    // Use real display frames for input and motion. Each full launch follows
    // the same unassisted path. Exactly one save per ball is available.
    for (let i = 0; i < 6; i++) {
        if (mobile) await touch(page, 'touchStart', await point(page, 'Hold to launch'));
        else await key(page, 'Space', 'rawKeyDown');
        await page.shows(/Charge 100%/);
        if (mobile) await touch(page, 'touchEnd');
        else await key(page, 'Space', 'keyUp');
        await page.shows(/Ball in play/);
        await page.shows(/Hold .*launch|Game over/);
        const text = await page.text();
        assert.match(text, scored);
        assert.deepEqual(await page.evaluate(scorePosition), initial, 'Score moved after drain');
        assert.match(text, i % 2 ? /Crash bonus/ : /Ball saved/);
        if (i !== 5) assert.match(text, new RegExp(`Ball ${1 + Math.floor((i + 1) / 2)}/3`));
    }
    const text = await page.text();
    assert.match(text, /Game over/);
    const score = text.match(/Final score\s+([1-9][\d,]*)/)?.[1];
    assert.equal(score, '130,500', text);
    await (mobile ? tap : click)(page, 'New game');
    await page.shows(fresh);
    assert.deepEqual(await page.evaluate(scorePosition), initial, 'Score moved on restart');
    await page('Network.setBlockedURLs', { urls: [] });
    await page('Network.overrideNetworkState', {
        offline: false, latency: 0, downloadThroughput: -1, uploadThroughput: -1,
    });
    return score;
}
