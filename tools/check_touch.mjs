import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { newPage } from './chrome.mjs';
import {
    buttons, charging, checkCatchAndFlip, expectBats, fresh, liveCanvas, offlineGame, point, scored, tap, touch,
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
    assert.equal(targets.length, 9);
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
    await page.load();
    await expectBats(page, 'dd');
}

async function menu(page) {
    await tap(page, 'Menu');
    await page.shows(/How to play/);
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
    await tap(page, 'Mute');
    await page.shows(/Unmute/);
    await tap(page, 'Unmute');
    await tap(page, 'Back to table');
    await page.shows(/^Resume$/m);
    await tap(page, 'Resume');
    await page.shows(/Hold to launch/);
}

async function livePlay(page) {
    await touch(page, 'touchStart', await point(page, 'Hold to launch'));
    await page.shows(/Charge 100%/);
    await touch(page, 'touchEnd');
    await page.shows(/Ball in play/);
    await page.shows(scored);
    await touch(page, 'touchStart', await point(page, 'Nudge up'));
    await touch(page, 'touchCancel');
    await tap(page, 'Nudge left');
    await delay(70);
    assert.doesNotMatch(await page.text(), /Tilt/);
    await tap(page, 'Nudge right');
    await page.shows(/Tilt warning/);
    await tap(page, 'Nudge up');
    await page.shows(/Flippers and scoring/);
    await tap(page, 'Pause');
    await page.shows(/^Resume$/m);
    await tap(page, 'Resume');
    await page.shows(/Ball in play/);
}

export async function checkTouch() {
    const page = await newPage({ mobile: true, width: 360, height: 600 });
    await page.load();
    await expectBats(page, 'dd');
    await fits(page, 360, 600);
    await fingers(page);
    await skillShot(page);
    await checkCatchAndFlip(page, true);
    await menu(page);
    console.log('Portrait touch sizing, hold, move, release, cancel and menu passed');
    await interrupt(page);
    await fingers(page);
    await fits(page, 600, 360);
    await menu(page);
    await livePlay(page);
    console.log('Touch rotation, landscape, full-charge launch, canceled nudge and tilt passed');
    await page.load();
    await expectBats(page, 'dd');
    const score = await offlineGame(page, true);
    await tap(page, 'Menu');
    await page.shows(/How to play/);
    await tap(page, 'Scores');
    await page.shows(/Your top ten/);
    assert.ok((await page.text()).includes(score));
    await page.close();
    console.log(`Portrait and landscape, dual touch, canceled charge, rotation, tilt, menus and touch-only game (${score}) passed`);
}
