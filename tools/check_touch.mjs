import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { newPage } from './chrome.mjs';
import { checkLaunch } from './check_launch.mjs';
import {
    buildId, buttons, charging, checkCatchAndFlip, expectBats, fresh, key, liveCanvas, nudgePixels, offlineGame, point, scored, tableScale, tap, touch,
} from './play.mjs';

function overlap(a, b) {
    return Math.abs(a.x - b.x) < (a.width + b.width) / 2 &&
        Math.abs(a.y - b.y) < (a.height + b.height) / 2;
}

async function fits(page, width, height) {
    const frame = await page.evaluate(`(() => {
        const root = document.documentElement;
        const r = ${liveCanvas}.getBoundingClientRect();
        return {
            w: root.scrollWidth, h: root.scrollHeight, scale: visualViewport.scale,
            x: scrollX, y: scrollY,
            field: { x: r.x + r.width / 2, y: r.y + r.height / 2, width: r.width, height: r.height },
        };
    })()`);
    assert.deepEqual([frame.w, frame.h, frame.scale, frame.x, frame.y], [width, height, 1, 0, 0]);
    assert.ok(frame.field.height >= 300 && frame.field.width >= 186, JSON.stringify(frame));
    const targets = await page.evaluate(buttons);
    assert.equal(targets.length, 6);
    assert.ok(targets.every(pad => !/nudge/i.test(pad.label)));
    frame.field.playWidth = 474 * tableScale(frame.field.width, frame.field.height);
    assert.ok(frame.field.playWidth / 3 >= 44);
    for (const [i, pad] of targets.entries()) {
        assert.ok(pad.width >= 44 && pad.height >= 44, JSON.stringify(pad));
        for (const box of [frame.field, ...targets.slice(0, i)]) {
            assert.ok(!overlap(box, pad), JSON.stringify({ box, pad }));
        }
    }
    for (const box of [frame.field, ...targets]) {
        assert.ok(box.x - box.width / 2 >= 0 && box.x + box.width / 2 <= width, JSON.stringify(box));
        assert.ok(box.y - box.height / 2 >= 0 && box.y + box.height / 2 <= height, JSON.stringify(box));
    }
    assert.match(await page.text(), /Ball [1-3]\/3[\s\S]*Cadet[\s\S]*Fuel/);
    return frame.field;
}

async function fingers(page) {
    const left = await point(page, 'Left flipper', 1);
    const right = await point(page, 'Right flipper', 2);
    await touch(page, 'touchStart', left, right);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd', right);
    await expectBats(page, 'ud');
    await touch(page, 'touchMove', { ...left, y: left.y - 120 });
    await touch(page, 'touchEnd');
    await expectBats(page, 'dd');
    await touch(page, 'touchStart', left, right);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd', left);
    await expectBats(page, 'du');
    await touch(page, 'touchCancel');
    await expectBats(page, 'dd');
}

// A quick replacement finger can land before the other hand leaves.
// The visible arm stays up until the last owner of that pad lets go.
async function rollover(page) {
    const left = await point(page, 'Left flipper', 17);
    const right = await point(page, 'Right flipper', 42);
    for (const [up, down] of [[left, right], [right, left]]) {
        await touch(page, 'touchStart', up, down);
        await expectBats(page, 'uu');
        await touch(page, 'touchEnd');
        await expectBats(page, 'dd');

        await touch(page, 'touchStart', up, down);
        await touch(page, 'touchEnd', up);
        await touch(page, 'touchStart', down, { ...up, id: 53 });
        await expectBats(page, 'uu');
        await touch(page, 'touchCancel');
        await expectBats(page, 'dd');
    }
    await touch(page, 'touchStart', left, right, { ...left, id: 21, x: left.x + 9 });
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd', left);
    await delay(65);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd');
    await expectBats(page, 'dd');

    await key(page, 'Slash', 'rawKeyDown');
    await touch(page, 'touchStart', left, right);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd');
    await expectBats(page, 'du');
    await key(page, 'Slash', 'keyUp');
    await expectBats(page, 'dd');
}

async function missedRelease(page) {
    const fills = () => page.evaluate(`[...document.querySelectorAll('button,[role=button]')]
        .filter(pad => (pad.ariaLabel || pad.innerText).includes('flipper'))
        .map(pad => getComputedStyle(pad).backgroundColor)`);
    const resting = await fills();
    assert.equal(resting.length, 2);
    // Keep actual browser touches. Interrupt just the bubbling release
    // between the pad and the window to reproduce a missing host event.
    const interruptUp = () => page.evaluate(
        "document.addEventListener('pointerup', e => e.stopPropagation(), {once: true})",
    );
    for (const side of ['Left', 'Right']) {
        const left = await point(page, 'Left flipper', 7);
        const right = await point(page, 'Right flipper', 11);
        await touch(page, 'touchStart', left, right);
        await expectBats(page, 'uu');
        const held = await fills();
        assert.ok(held.every((color, i) => color !== resting[i]), 'Both pads should light up');
        await interruptUp();
        await touch(page, 'touchEnd', side === 'Left' ? left : right);
        await expectBats(page, side === 'Left' ? 'du' : 'ud');
        const expected = side === 'Left' ? [resting[0], held[1]] : [held[0], resting[1]];
        assert.deepEqual(await fills(), expected, 'Only the held pad should remain lit');
        await touch(page, 'touchEnd');
        await expectBats(page, 'dd');
        assert.deepEqual(await fills(), resting, 'Pad still looks pressed after both fingers lifted');
    }
    await touch(page, 'touchStart', await point(page, 'Hold to launch'));
    await page.shows(charging);
    await interruptUp();
    await touch(page, 'touchEnd');
    await page.shows(/Hold to launch/);
    assert.match(await page.text(), fresh);
    // Lose all pointer releases before the game sees them. Touch events
    // still report the last finger leaving one pad and then the screen.
    const blocked = await page('Page.addScriptToEvaluateOnNewDocument', {
        source: `for (const name of ['pointerup', 'lostpointercapture'])
            window.addEventListener(name, event => event.stopImmediatePropagation(), true)`,
    });
    await page.load();
    await expectBats(page, 'dd');
    await key(page, 'KeyZ', 'rawKeyDown');
    const left = await point(page, 'Left flipper', 4);
    const right = await point(page, 'Right flipper', 8);
    await touch(page, 'touchStart', left, right);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd', right);
    await expectBats(page, 'ud');
    await touch(page, 'touchStart', left, right);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd');
    await expectBats(page, 'ud');
    await key(page, 'KeyZ', 'keyUp');
    await expectBats(page, 'dd');
    assert.deepEqual(await fills(), resting);
    await page('Page.removeScriptToEvaluateOnNewDocument', blocked);
    await page.load();
    await expectBats(page, 'dd');
}

async function liveRelease(page, field) {
    await tap(page, 'Hold to launch');
    await page.shows(/Ball in play/);
    const left = await point(page, 'Left flipper', 6);
    const right = await point(page, 'Right flipper', 12);
    for (const first of [left, right]) {
        await touch(page, 'touchStart', left, right);
        await expectBats(page, 'uu');
        await touch(page, 'touchEnd', first);
        await expectBats(page, first === left ? 'du' : 'ud');
        await touch(page, 'touchEnd');
        await expectBats(page, 'dd');
    }
    await touch(page, 'touchStart', right, left);
    await expectBats(page, 'uu');
    await touch(page, 'touchEnd');
    await expectBats(page, 'dd');
    assert.match(await page.text(), /Ball in play/);
    await page.shows(scored);
    await interruptedTap(page, tapSpots(field)[1]);
    await page.load();
    await expectBats(page, 'dd');
}

// Keep a finger on the table through pause and resume. Its eventual
// release belongs to the interrupted gesture.
async function interruptedTap(page, held) {
    await touch(page, 'touchStart', held);
    for (const label of ['Pause', 'Resume']) {
        const button = await point(page, label, 17);
        await touch(page, 'touchStart', held, button);
        await touch(page, 'touchEnd', button);
        await page.shows(label === 'Pause' ? /^Resume$/m : /Ball in play/);
    }
    await touch(page, 'touchEnd');
    await delay(80);
    assert.equal(await page.evaluate(nudgePixels), '000');
}

async function interrupt(page) {
    const launch = await point(page, 'Hold to launch', 3);
    await touch(page, 'touchStart', launch);
    await page.shows(charging);
    await touch(page, 'touchCancel');
    await page.shows(/Hold to launch/);
    assert.match(await page.text(), fresh);
    const left = await point(page, 'Left flipper', 1);
    await touch(page, 'touchStart', launch, left);
    await page.shows(charging);
    await expectBats(page, 'ud');
    await page.size(600, 360);
    await page.shows(/^Resume$/m);
    await touch(page, 'touchEnd');
    await expectBats(page, 'dd');
    assert.match(await page.text(), fresh);
    await tap(page, 'Resume');
    await page.shows(/Hold to launch/);
    await expectBats(page, 'dd');
}

async function skillShot(page) {
    const field = await fits(page, 360, 600);
    await touch(page, 'touchStart', await point(page, 'Hold to launch'));
    await delay(42);
    await touch(page, 'touchEnd');
    await page.shows(/Skill shot \+[\d,]+/);
    await page.shows(/Reflex/);
    assert.deepEqual(await fits(page, 360, 600), field);
    // Previewing a shot runs a separate ball while this one is paused.
    const score = (await page.text()).match(scored)?.[0];
    assert.ok(score);
    await tap(page, 'Menu');
    await page.shows(/How to play/);
    await tap(page, 'Shot map');
    await page.shows(/Flip at 458 ms/);
    await tap(page, 'Left catch');
    await page.shows(/Flip at 567 ms/);
    await tap(page, 'Back to table');
    await page.shows(/^Resume$/m);
    assert.equal((await page.text()).match(scored)?.[0], score);
    await tap(page, 'Resume');
    await page.shows(/Ball in play/);
    assert.equal((await page.text()).match(scored)?.[0], score);
    await page.load();
    await expectBats(page, 'dd');
}

// The gold destination ring is part of the actual illustration. Check
// that it is on screen and follows the selected shot, even on short phones.
const destination = (x, y) => `(() => {
    const diagram = [...document.querySelectorAll('canvas')]
        .filter(c => c.getBoundingClientRect().height > 160).at(-1);
    if (!diagram) return false;
    const box = diagram.getBoundingClientRect();
    if (box.left < 0 || box.top < 0 || box.bottom > innerHeight || box.right > innerWidth) return false;
    const scale = (${tableScale})(box.width, box.height);
    const ctx = diagram.getContext('2d');
    const rx = scale * diagram.width / box.width, ry = scale * diagram.height / box.height;
    let gold = 0;
    for (let i = 0; i < 24; i++) {
        const a = i * Math.PI / 12;
        const u = diagram.width / 2 + (${x} - 205 + Math.cos(a) * 12) * rx;
        const v = diagram.height / 2 + (${y} - 300 + Math.sin(a) * 12) * ry;
        const [r, g, b] = ctx.getImageData(u, v, 1, 1).data;
        if (r > 150 && g > 100 && r > g && g > b + 36) gold++;
    }
    return gold >= 8;
})()`;

async function shotMap(page) {
    await tap(page, 'Shot map');
    await page.shows(/Flip at 458 ms/);
    // Trace every example on small screens. Switches on the way up must
    // not truncate the paths to the bumpers, Black Hole or bank shots.
    async function check([ms, x, y]) {
        await page.shows(new RegExp(`Flip at ${ms} ms`));
        await page.wait(destination(x, y));
    }
    async function walk(shots, start) {
        await check(shots[start]);
        for (let i = start - 1; i >= 0; i--) {
            await tap(page, 'Earlier flip');
            await check(shots[i]);
        }
        for (const shot of shots.slice(1)) {
            await tap(page, 'Later flip');
            await check(shot);
        }
    }
    await walk([
        [333, 299, 324], [375, 318, 211], [383, 271, 327], [400, 326, 128],
        [450, 256, 212], [458, 257, 103], [467, 240, 212], [483, 223, 214],
        [533, 245, 87], [550, 330, 105], [583, 148, 252], [592, 99, 117],
        [642, 38, 71], [650, 68, 214], [675, 89, 24], [683, 135, 66],
        [692, 294, 68],
    ], 5);
    await tap(page, 'Left catch');
    await walk([
        [333, 86, 324], [375, 69, 213], [400, 103, 244], [417, 119, 285],
        [433, 104, 120], [450, 126, 186], [467, 147, 253], [500, 184, 188],
        [508, 221, 109], [533, 245, 87], [567, 255, 102], [608, 329, 82],
        [642, 320, 192], [675, 204, 127], [692, 44, 113],
    ], 10);
    await tap(page, 'Guide text');
    await page.shows(/How to play/);
}

async function menu(page) {
    await tap(page, 'Menu');
    await page.shows(/How to play/);
    assert.match(await page.text(), buildId);
    for (const button of await page.evaluate(buttons)) {
        assert.ok(button.width >= 44 && button.height >= 44, JSON.stringify(button));
    }
    await tap(page, 'Scores');
    await page.shows(/Your top ten/);
    await tap(page, 'Keys');
    await page.shows(/Choose an action/);
    await tap(page, 'Guide');
    await page.shows(/How to play/);
    await page.shows(/Hold\s+to\s+catch\s+a\s+return/);
    await page.shows(/Tap\s+the\s+middle\s+to\s+nudge\s+up/);
    await shotMap(page);
    await tap(page, 'Mute');
    await page.shows(/Unmute/);
    await tap(page, 'Unmute');
    await tap(page, 'Back to table');
    await page.shows(/^Resume$/m);
    await tap(page, 'Resume');
    await page.shows(/Hold to launch/);
}

function tapSpots(field) {
    const width = field.playWidth;
    return [-1, 0, 1].map((offset, i) => ({
        x: field.x + offset * width / 3, y: field.y, id: 10 + i,
    }));
}

async function discardedTaps(page, field, hands) {
    const [left, middle, right] = tapSpots(field);
    // This point is in the side margin of the canvas, outside the cabinet.
    const margin = { ...left, x: field.x - field.width / 2 + 2 };
    assert.ok(margin.x < field.x - field.playWidth / 2);
    await touch(page, 'touchStart', ...hands, margin);
    await touch(page, 'touchEnd', margin);
    // A drag into or across the playfield, even if it returns to the
    // starting spot, must not become a nudge.
    await touch(page, 'touchMove', { ...hands[0], x: left.x, y: left.y }, hands[1]);
    await touch(page, 'touchEnd', hands[0]);
    await expectBats(page, 'du');
    await touch(page, 'touchStart', hands[1], middle);
    await touch(page, 'touchMove', hands[1], { ...middle, x: right.x });
    await touch(page, 'touchMove', hands[1], middle);
    await touch(page, 'touchEnd', middle);
    await touch(page, 'touchStart', hands[1], left);
    await touch(page, 'touchCancel');
    await expectBats(page, 'dd');
    assert.equal(await page.evaluate(nudgePixels), '000');
}

async function livePlay(page, field, portrait) {
    const hands = [await point(page, 'Left flipper', 4), await point(page, 'Right flipper', 7)];
    await touch(page, 'touchStart', await point(page, 'Hold to launch'));
    await page.shows(/Charge 100%/);
    await touch(page, 'touchEnd');
    await page.shows(/Ball in play/);
    await page.shows(scored);
    await touch(page, 'touchStart', ...hands);
    await expectBats(page, 'uu');
    await page.shows(/Release, then flip on blue/);
    await discardedTaps(page, field, hands);
    await touch(page, 'touchStart', ...hands);
    await expectBats(page, 'uu');
    const spots = tapSpots(field);
    const directions = portrait ? [0, 1, 2] : [1, 2, 0];
    for (const direction of directions.slice(0, 2)) {
        const spot = spots[direction];
        await touch(page, 'touchStart', ...hands, spot);
        if (direction === directions[0]) {
            await delay(80);
            assert.equal(await page.evaluate(nudgePixels), '000');
        }
        await touch(page, 'touchEnd', spot);
        const pulse = ['100', '010', '001'][direction];
        await page.wait(`${nudgePixels} === '${pulse}'`);
        await expectBats(page, 'uu');
        if (direction === directions[0]) assert.doesNotMatch(await page.text(), /Tilt/);
    }
    await page.shows(/Tilt warning/);
    const last = spots[directions[2]];
    await touch(page, 'touchStart', ...hands, last);
    await touch(page, 'touchEnd', last);
    await page.shows(/Flippers\s+and\s+scoring/);
    await touch(page, 'touchEnd');
    await expectBats(page, 'dd');
    await tap(page, 'Pause');
    await page.shows(/^Resume$/m);
    await tap(page, 'Resume');
    await page.shows(/Ball in play/);
    await page.load();
    await expectBats(page, 'dd');
    assert.doesNotMatch(await page.text(), /Tilt/);
}

export async function checkTouch() {
    const page = await newPage({ mobile: true, width: 390, height: 844 });
    await checkLaunch(page);
    await page.size(360, 600);
    await page.load();
    await expectBats(page, 'dd');
    const portrait = await fits(page, 360, 600);
    await fingers(page);
    await rollover(page);
    await missedRelease(page);
    await liveRelease(page, portrait);
    console.log('Concurrent release, rapid re-press, interrupted finger and independent key holds passed');
    await skillShot(page);
    await checkCatchAndFlip(page, true);
    await menu(page);
    await livePlay(page, portrait, true);
    console.log('Portrait touch sizing, hold, move, release, cancel and menu passed');
    await interrupt(page);
    await fingers(page);
    await rollover(page);
    const landscape = await fits(page, 600, 360);
    await liveRelease(page, landscape);
    await menu(page);
    await livePlay(page, landscape, false);
    console.log('All three playfield nudges with both flippers held, drag, cancel and tilt passed in both orientations');
    const score = await offlineGame(page, true);
    await tap(page, 'Menu');
    await page.shows(/How to play/);
    await tap(page, 'Scores');
    await page.shows(/Your top ten/);
    assert.ok((await page.text()).includes(score));
    // At the shortest portrait size the axle used to cover the
    // destination ring. Check at the actual phone scale.
    await page.size(320, 568);
    await page.load();
    await expectBats(page, 'dd');
    await tap(page, 'Menu');
    await page.shows(/Shot map/);
    await shotMap(page);
    await page.close();
    console.log(`Portrait and landscape, dual touch, canceled charge, rotation, tilt, menus and touch-only game (${score}) passed`);
}
