// Mobile controls on the packaged page. All gestures go through the
// browser, including when its pointer and touch streams disagree.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import {
    buttons, charging, expectBats, fresh, liveCanvas, plunger, point, press, tableScale, tap, touch,
} from './play.mjs';

async function ready(page) {
    await page.load();
    await page.wait(plunger);
}

async function launched(page, pad) {
    await touch(page, 'touchStart', pad);
    await page.shows(charging);
    await touch(page, 'touchEnd');
    await page.shows(/Ball in play/);
    await page.wait('!(' + plunger + ')');
}

async function launchInputs(page) {
    await ready(page);
    const pad = await point(page, 'Hold to launch');
    // A wrapped or hidden event constructor can break instanceof even
    // when the browser is otherwise delivering normal touch pointers.
    await page.evaluate('window.PointerEvent = class extends PointerEvent {}');
    await launched(page, pad);

    await ready(page);
    await page.evaluate(`document.addEventListener('pointerdown', event => {
        window.dispatchEvent(new PointerEvent('lostpointercapture', {
            pointerId: event.pointerId, pointerType: 'touch', buttons: 0,
        }));
    })`);
    await launched(page, pad);

    await ready(page);
    await page.evaluate(`for (const type of ['pointerdown', 'pointerup', 'pointercancel'])
        document.addEventListener(type, event => event.stopPropagation(), true)`);
    await touch(page, 'touchStart', pad);
    await page.shows(charging);
    await touch(page, 'touchCancel');
    await page.shows(/Hold to launch/);
    assert.match(await page.text(), fresh);
    const left = await point(page, 'Left flipper', 5);
    await touch(page, 'touchStart', left, pad);
    await expectBats(page, 'ud');
    await page.shows(charging);
    await touch(page, 'touchEnd', pad);
    await page.shows(/Ball in play/);
    await expectBats(page, 'ud');
    await touch(page, 'touchEnd');
    await expectBats(page, 'dd');

    await ready(page);
    const field = await page.evaluate(liveCanvas + '.getBoundingClientRect().toJSON()');
    const scale = tableScale(field.width, field.height);
    await launched(page, {
        x: field.x + field.width / 2 + 189 * scale,
        y: field.y + field.height / 2 + 266 * scale, id: 8,
    });

    const launch = `[...document.querySelectorAll('button,[role=button]')]
        .find(b => b.ariaLabel?.includes('to launch'))`;
    for (const activation of ['click', 'focus']) {
        await ready(page);
        await page.evaluate(launch + '.' + activation + '()');
        if (activation === 'focus') await press(page, 'Enter');
        await page.shows(/Ball in play/);
        await page.wait('!(' + plunger + ')');
    }
}

function watchAudio() {
    Object.defineProperty(navigator, 'platform', { value: 'iPhone' });
    Object.defineProperty(navigator, 'audioSession', { value: { type: 'auto' } });
    let activated = false;
    for (const name of ['touchend', 'pointerup']) {
        window.addEventListener(name, () => { activated = true; }, true);
    }
    window.AudioContext = class extends AudioContext {
        constructor(...args) {
            if (window.denyAudio || !activated || navigator.audioSession.type !== 'playback') {
                throw new DOMException('Tap to enable media playback', 'NotAllowedError');
            }
            super(...args);
            window.output = this;
        }
        decodeAudioData() { return Promise.reject(new DOMException('No file decoder')); }
    };
    // Measure actual samples on the final output path, downstream of gain.
    const connect = AudioNode.prototype.connect;
    window.peak = 0;
    AudioNode.prototype.connect = function (target, ...args) {
        if (target instanceof AudioDestinationNode) {
            const meter = target.context.createAnalyser();
            meter.fftSize = 4096;
            connect.call(this, meter);
            const buffer = new Float32Array(meter.fftSize);
            const until = performance.now() + 800;
            const sample = () => {
                meter.getFloatTimeDomainData(buffer);
                for (const value of buffer) window.peak = Math.max(window.peak, Math.abs(value));
                if (performance.now() < until) requestAnimationFrame(sample);
            };
            requestAnimationFrame(sample);
        }
        return connect.call(this, target, ...args);
    };
}

async function touchAudio(page) {
    const probe = await page('Page.addScriptToEvaluateOnNewDocument', { source: '(' + watchAudio + ')()' });
    await page.load();
    await page('Page.removeScriptToEvaluateOnNewDocument', probe);
    await page.shows(/Hold to launch/);
    assert.equal(await page.evaluate('navigator.audioSession.type'), 'auto');
    await touch(page, 'touchStart', await point(page, 'Hold to launch'));
    await page.shows(charging);
    assert.equal(await page.evaluate('window.peak'), 0);
    await touch(page, 'touchEnd');
    await page.shows(/Ball in play/);
    await page.wait('window.peak > 0.05');
    assert.equal(await page.evaluate('navigator.audioSession.type'), 'playback');
    await tap(page, 'Mute');
    await page.wait(`${buttons}.some(pad => pad.label === 'Unmute')`);
    await page.wait("navigator.audioSession.type === 'auto'");
    await delay(900);
    await page.evaluate('window.peak = 0');
    await tap(page, 'Left flipper');
    await delay(130);
    assert.equal(await page.evaluate('window.peak'), 0);
    await tap(page, 'Unmute');
    await page.wait(`${buttons}.some(pad => pad.label === 'Mute')`);
    await page.wait('window.peak > 0.05');
    await page.evaluate('window.output.suspend()');
    await page.wait('window.output.state === "suspended"');
    await delay(900);
    await page.evaluate('window.peak = 0');
    await touch(page, 'touchStart', await point(page, 'Right flipper'));
    await expectBats(page, 'du');
    await touch(page, 'touchEnd');
    await page.wait('window.output.state === "running" && window.peak > 0.05');

    // A rejected unlock must offer a real retry. Muting while a prior
    // context is closing must not let its stale promises change the icon.
    await tap(page, 'Mute');
    await page.wait("navigator.audioSession.type === 'auto'");
    await page.evaluate('window.denyAudio = true');
    await tap(page, 'Unmute');
    await page.wait(`${buttons}.some(pad => pad.label === 'Retry sound')`);
    await delay(900);
    await page.evaluate('window.peak = 0; window.denyAudio = false');
    await tap(page, 'Retry sound');
    await page.wait('window.peak > 0.05');
    await page.wait(`${buttons}.some(pad => pad.label === 'Mute')`);
}

// A touch iPad can report the desktop platform. Require a real media
// playback and decode the clip it played, ignoring a silent unlock.
function watchMedia(mode) {
    Object.defineProperty(navigator, 'platform', { value: 'MacIntel' });
    Object.defineProperty(navigator, 'audioSession', { value: mode ? { type: 'auto' } : undefined });
    if (mode === 'stalled') {
        window.AudioContext = class extends AudioContext {
            get state() { return 'suspended'; }
            resume() { return new Promise(() => {}); }
        };
    }
    window.audible = 0;
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
        const url = this.src;
        const started = play.call(this);
        started.then(async () => {
            const bytes = await (await fetch(url)).arrayBuffer();
            const decoder = new OfflineAudioContext(1, 24000, 24000);
            const clip = await decoder.decodeAudioData(bytes);
            if (clip.getChannelData(0).some(v => Math.abs(v) > 0.05)) window.audible++;
        }, () => {});
        return started;
    };
}

async function readyWithMedia(page, mode = null) {
    const source = `(${watchMedia})(${JSON.stringify(mode)})`;
    const probe = await page('Page.addScriptToEvaluateOnNewDocument', { source });
    await ready(page);
    await page('Page.removeScriptToEvaluateOnNewDocument', probe);
}

async function muteClips(page) {
    await page.wait('window.audible > 0');
    await tap(page, 'Mute');
    await page.wait(`${buttons}.some(pad => pad.label === 'Unmute')`);
    await delay(300);
    await page.evaluate('window.audible = 0');
}

async function mediaFallback(page) {
    await readyWithMedia(page);
    await tap(page, 'Hold to launch');
    await page.shows(/Ball in play/);
    await muteClips(page);
    await tap(page, 'Left flipper');
    await delay(170);
    assert.equal(await page.evaluate('window.audible'), 0);
    await tap(page, 'Unmute');
    await page.wait('window.audible > 0');

    await readyWithMedia(page, 'stalled');
    await tap(page, 'Hold to launch');
    await page.shows(/Ball in play/);
    await page.wait(`${buttons}.some(pad => pad.label === 'Retry sound')`);
    await tap(page, 'Retry sound');
    await page.wait('window.audible > 0');
    await page.wait(`${buttons}.some(pad => pad.label === 'Mute')`);
}

// A browser can report healthy playback even if the speaker stays silent.
// Check both directions of the manual switch and the chime in the guide.
async function chooseOutput(page) {
    await readyWithMedia(page, 'running');
    await tap(page, 'Menu');
    await page.shows(/How to play/);
    await page.wait("navigator.audioSession.type === 'playback'");
    assert.equal(await page.evaluate('window.audible'), 0);
    await tap(page, 'Use audio clips');
    await page.wait("navigator.audioSession.type === 'auto'");
    await muteClips(page);
    await tap(page, 'Unmute');
    await page.wait('window.audible > 0');
    await tap(page, 'Back to table');
    await page.shows(/^Resume$/m);
    await tap(page, 'Resume');
    await page.shows(/^Hold to launch$/m);
    await page.evaluate('window.audible = 0');
    await tap(page, 'Hold to launch');
    await page.shows(/Ball in play/);
    await page.wait('window.audible > 0');
    await tap(page, 'Menu');
    await page.shows(/Use automatic sound/);
    await tap(page, 'Use automatic sound');
    await page.wait("navigator.audioSession.type === 'playback'");
    await page.shows(/Use audio clips/);
}

export async function checkLaunch(page) {
    await launchInputs(page);
    await touchAudio(page);
    await mediaFallback(page);
    await chooseOutput(page);
    console.log('Launch pad, shooter lane, alternate activation, touch fallback and audio output passed');
}
