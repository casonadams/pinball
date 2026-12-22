// Exercise the packaged game with incomplete browser event streams. The
// gestures still come from the browser, including their order and timing.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { newPage } from './chrome.mjs';
import { charging, expectBats, flipperPixels, fresh, plunger, point, scored, tap, touch } from './play.mjs';

function skipWindowStarts() {
    const listen = window.addEventListener;
    window.addEventListener = function (type, handler, options) {
        if (options === true && (type === 'pointerdown' || type === 'touchstart')) return;
        return listen.call(this, type, handler, options);
    };
}

function signedPointers() {
    const getId = Object.getOwnPropertyDescriptor(PointerEvent.prototype, 'pointerId').get;
    Object.defineProperty(PointerEvent.prototype, 'pointerId', {
        get() { return -getId.call(this); },
    });
}

function sharedPointer() {
    Object.defineProperty(PointerEvent.prototype, 'pointerId', { get: () => 0 });
}

function touchTargetOnly() {
    for (const type of ['pointerdown', 'pointerup', 'pointercancel']) {
        document.addEventListener(type, event => event.stopPropagation(), true);
    }
    Object.defineProperty(Touch.prototype, 'target', { get: () => null });
}

function touchCoordinatesOnly() {
    for (const type of ['pointerdown', 'pointerup', 'pointercancel']) {
        window.addEventListener(type, event => event.stopImmediatePropagation(), true);
    }
    Object.defineProperty(Touch.prototype, 'target', { get: () => null });
    Object.defineProperty(TouchEvent.prototype, 'target', { get: () => document });
}

function anonymousPointers() {
    // Without a usable ID the host can still report a button press,
    // as for Menu, while it cannot identify the changed touch point.
    Object.defineProperty(PointerEvent.prototype, 'pointerId', { get: () => NaN });
    for (const type of ['touchstart', 'touchend', 'touchcancel']) {
        window.addEventListener(type, event => event.stopImmediatePropagation(), true);
    }
}

async function load(page, ...scenarios) {
    const script = await page('Page.addScriptToEvaluateOnNewDocument', {
        source: scenarios.map(scenario => '(' + scenario + ')();').join('\n'),
    });
    await page.load();
    await page('Page.removeScriptToEvaluateOnNewDocument', script);
    await page.wait(plunger);
}

const padColor = (page, { x, y }) => page.evaluate(
    `getComputedStyle(document.elementFromPoint(${x}, ${y}).closest('button,[role=button]')).backgroundColor`,
);

async function buttonsOnly(page) {
    await load(page, anonymousPointers, skipWindowStarts);
    await tap(page, 'Menu');
    await page.shows(/How to play/);
    await tap(page, 'Back to table');
    await page.shows(/^Resume$/m);
    await tap(page, 'Resume');
    await page.shows(/Hold to launch/);
    for (const [label, state] of [['Left flipper', 'ud'], ['Right flipper', 'du']]) {
        const pad = await point(page, label);
        const resting = await padColor(page, pad);
        await touch(page, 'touchStart', pad);
        await expectBats(page, state);
        assert.notEqual(await padColor(page, pad), resting);
        await touch(page, 'touchEnd');
        await expectBats(page, 'dd');
        assert.equal(await padColor(page, pad), resting);
    }
    const launch = await point(page, 'Hold to launch');
    const ready = await padColor(page, launch);
    await touch(page, 'touchStart', launch);
    await page.shows(charging);
    assert.notEqual(await padColor(page, launch), ready);
    await touch(page, 'touchCancel');
    await page.shows(/Hold to launch/);
    assert.equal(await padColor(page, launch), ready);
    assert.match(await page.text(), fresh);
    await touch(page, 'touchStart', launch);
    await page.shows(/Charge 100%/);
    await touch(page, 'touchEnd');
    await page.shows(/Ball in play/);
    await page.wait('!(' + plunger + ')');
    await page.shows(scored);
    console.log('Menu, flippers, cancel and launch passed with only button events');
}

async function exercise(page, scenario) {
    await load(page, scenario);
    const left = await point(page, 'Left flipper', 8);
    const right = await point(page, 'Right flipper', 3);
    const launch = await point(page, 'Hold to launch', 1);
    const down = (...points) => touch(page, 'touchStart', ...points);
    const up = (...points) => touch(page, 'touchEnd', ...points);
    const held = async (arms) => {
        // A transient flash on the first frame is insufficient for a catch.
        await expectBats(page, arms);
        await delay(115);
        assert.equal(await page.evaluate(flipperPixels), arms, scenario.name);
    };
    await down(left);
    await held('ud');
    await down(left, right);
    await held('uu');
    await up(left);
    await held('du');
    await up();
    await expectBats(page, 'dd');

    await down(launch);
    await page.shows(charging);
    await down(launch, right);
    await held('du');
    await touch(page, 'touchCancel');
    await page.shows(/Hold to launch/);
    await expectBats(page, 'dd');
    assert.match(await page.text(), fresh);
    await down(launch);
    await down(launch, left);
    await held('ud');
    await up(left);
    await held('dd');
    await page.shows(/Charge 100%/);
    await up();
    await page.shows(/Ball in play/);
    await page.wait('!(' + plunger + ')');
    await page.shows(scored);
    console.log(scenario.name, 'passed independent holds, canceled charge and full launch');
}

export async function checkPads() {
    const page = await newPage({ mobile: true, width: 390, height: 759 });
    await buttonsOnly(page);
    for (const scenario of [skipWindowStarts, signedPointers, sharedPointer, anonymousPointers, touchTargetOnly, touchCoordinatesOnly]) {
        await exercise(page, scenario);
    }
    await page.close();
}
