import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { checkRequests, closeBrowser, newPage } from './chrome.mjs';
import {
    buildId, catchLights, charging, checkCatchAndFlip, click, expectBats, fresh, key, liveCanvas, offlineGame,
    point, press, scored,
} from './play.mjs';

async function checkKeyboard(page) {
    await page('Page.addScriptToEvaluateOnNewDocument', {
        source: `(() => {
            const start = AudioBufferSourceNode.prototype.start;
            window.pinballAudioStarts = 0;
            AudioBufferSourceNode.prototype.start = function (...args) {
                window.pinballAudioStarts++;
                return start.apply(this, args);
            };
        })()`,
    });
    await page.load();
    assert.match(await page.text(), fresh);
    await expectBats(page, 'dd');
    assert.equal(await page.evaluate('window.pinballAudioStarts'), 0);
    await key(page, 'KeyZ', 'rawKeyDown');
    await expectBats(page, 'ud');
    await key(page, 'Slash', 'rawKeyDown');
    await expectBats(page, 'uu');
    await key(page, 'KeyZ', 'keyUp');
    await expectBats(page, 'du');
    await key(page, 'Space', 'rawKeyDown');
    await page.shows(charging);
    await press(page, 'Escape');
    await key(page, 'Space', 'keyUp');
    await key(page, 'Slash', 'keyUp');
    await page.shows(/^Resume$/m);
    await expectBats(page, 'dd');
    assert.doesNotMatch(await page.text(), charging);
    await press(page, 'Escape');
    await page.shows(/Hold Space to launch/);
    await key(page, 'Space', 'rawKeyDown');
    await page.shows(charging);
    await page.evaluate("document.hasFocus = () => false; window.dispatchEvent(new FocusEvent('blur'))");
    await page.shows(/^Resume$/m);
    await key(page, 'Space', 'keyUp');
    await page.evaluate("delete document.hasFocus; window.dispatchEvent(new FocusEvent('focus'))");
    await delay(80);
    assert.match(await page.text(), /Resume/);
    assert.match(await page.text(), fresh);
    await press(page, 'Escape');
    await page.shows(/Hold Space to launch/);
}

async function checkGuideAndNudges(page) {
    const version = (await page.text()).match(buildId)?.[0];
    assert.ok(version, 'Expected a build ID below the desktop menu');
    // Reach the guide with the keyboard and leave it without resuming play.
    for (let i = 0; i < 8; i++) {
        await press(page, 'Tab');
        if (await page.evaluate("document.activeElement.innerText.trim() === 'How to play'")) break;
    }
    assert.equal(await page.evaluate('document.activeElement.innerText.trim()'), 'How to play');
    await press(page, 'Enter');
    await page.shows(/Back to table/);
    assert.equal((await page.text()).match(buildId)?.[0], version);
    await page.shows(/Only\s+the\s+upstroke\s+drives\s+a\s+shot/);
    await press(page, 'Escape');
    await page.shows(/^Resume$/m);
    await press(page, 'Tab');
    assert.equal(await page.evaluate('document.activeElement.innerText.trim()'), 'Resume');
    await press(page, 'Enter');
    await page.shows(/Hold Space to launch/);
    await press(page, 'Tab');
    assert.equal(await page.evaluate('document.activeElement.innerText.trim()'), 'Mute');
    await press(page, 'Space', 20);
    await page.shows(scored);
    assert.doesNotMatch(await page.text(), /Unmute/);
    await page.wait('window.pinballAudioStarts > 0');
    await key(page, 'KeyX', 'rawKeyDown');
    for (let i = 0; i < 4; i++) await key(page, 'KeyX', 'rawKeyDown', true);
    await key(page, 'KeyX', 'keyUp');
    await delay(80);
    assert.doesNotMatch(await page.text(), /Tilt/);
    await press(page, 'ArrowUp');
    await page.shows(/Tilt warning/);
    await press(page, 'Period');
    await page.shows(/Tilt\s+Flippers/);
    await press(page, 'Escape');
    await page.shows(/^Resume$/m);
    const paused = await page.text();
    await delay(250);
    assert.equal(await page.text(), paused);
    await aimAfterTilt(page);
    await page.load();
    assert.match(await page.text(), fresh);
    assert.doesNotMatch(await page.text(), /Resume/);
    console.log('Keyboard, simultaneous flippers, charge, focus, guide, scoring, sound, nudge repeat and tilt passed');
}

async function aimAfterTilt(page) {
    await click(page, 'Resume');
    await page.shows(/Tilt · No crash bonus/);
    await page.shows(/Hold Space to launch/);
    await key(page, 'KeyZ', 'rawKeyDown');
    await key(page, 'Space', 'rawKeyDown');
    await page.shows(/Aim · Target Practice/);
    await expectBats(page, 'ud');
    await page.wait(`${catchLights} === '10'`);
    await key(page, 'Space', 'keyUp');
    await page.shows(/LEFT CATCH/);
    await key(page, 'KeyZ', 'keyUp');
}

async function checkResize(page) {
    const { x, y } = await point(page, 'Hold Space to launch');
    const launch = { x, y, button: 'left', clickCount: 1 };
    await page('Input.dispatchMouseEvent', { ...launch, type: 'mousePressed', buttons: 1 });
    await page.shows(/Charge 100%/);
    await page('Input.dispatchMouseEvent', { ...launch, type: 'mouseReleased' });
    await page.shows(/Ball in play/);
    await page.size(640, 480);
    await page.shows(/Left flipper/);
    await page.shows(scored);
    const box = await page.evaluate(`${liveCanvas}.getBoundingClientRect().toJSON()`);
    assert.ok(box.height > 400 && box.width > 240 && box.top >= 0 && box.bottom <= 480);
    assert.match(await page.text(), /Ball in play/);
    await page.size(1280, 720);
    await page.shows(/How to play/);
    assert.match(await page.text(), scored);
    await press(page, 'Escape');
    await page.shows(/^Resume$/m);
    const paused = await page.text();
    await delay(1150);
    assert.equal(await page.text(), paused);
    await page.load();
    console.log('Mouse launch, live desktop resize, paused fuel and score, and fresh reload passed');
}

async function checkVisibility(page) {
    await page.load();
    await key(page, 'KeyZ', 'rawKeyDown');
    await key(page, 'Slash', 'rawKeyDown');
    await expectBats(page, 'uu');
    await key(page, 'Space', 'rawKeyDown');
    await page.shows(charging);
    await page('Page.setWebLifecycleState', { state: 'frozen' });
    await page('Page.setWebLifecycleState', { state: 'active' });
    await page('Page.bringToFront');
    await page.shows(/^Resume$/m);
    for (const code of ['Space', 'KeyZ', 'Slash']) await key(page, code, 'keyUp');
    assert.doesNotMatch(await page.text(), /Charge |Ball in play/);
    assert.match(await page.text(), fresh);
    console.log('Page freeze during a held launch paused play without firing');
}

async function checkRecords(page, score) {
    await page.load();
    await click(page, 'High scores');
    await page.shows(/Your top ten/);
    assert.ok((await page.text()).includes(score));
    await click(page, 'Keys');
    await page.shows(/Choose an action/);
    await click(page, 'Left flipper Z');
    await press(page, 'Slash');
    await page.shows(/already assigned/);
    await press(page, 'KeyA');
    await page.shows(/Left flipper\s+A/);
    await click(page, 'Mute');
    await page.shows(/Unmute/);
    await page.load();
    await page.shows(/Unmute/);
    await page.shows(/Flippers\s+A/);
    assert.ok((await page.text()).includes(score));
    await key(page, 'KeyA', 'rawKeyDown');
    await expectBats(page, 'ud');
    await key(page, 'KeyA', 'keyUp');
    await expectBats(page, 'dd');
    await click(page, 'Key bindings');
    await click(page, 'Reset bindings');
    await page.shows(/Left flipper\s+Z/);
    await click(page, 'Back to table');
    await page.shows(/^Resume$/m);
    console.log(`Offline game, restart and persistence of ${score}, mute and binding passed`);
}

async function checkRecordOrder(page) {
    const keys = await page.evaluate("Object.keys(localStorage).filter(key => key.endsWith('pinball.records.v1'))");
    assert.equal(keys.length, 1);
    const record = JSON.stringify(keys[0]);
    await page.evaluate(`localStorage.setItem(${record}, '0|z/ x.^|1234,60000,3888')`);
    await page.load();
    await click(page, 'High scores');
    await page.shows(/01\s+60,000\s+02\s+3,888\s+03\s+1,234/);
    const noReads = await page('Page.addScriptToEvaluateOnNewDocument', {
        source: "Storage.prototype.getItem = () => { throw new DOMException('Blocked read', 'SecurityError'); };",
    });
    await page.load();
    await page.shows(/Storage unavailable/);
    await click(page, 'Mute');
    await page.shows(/Unmute/);
    await page('Page.removeScriptToEvaluateOnNewDocument', noReads);
    await page.load();
    assert.equal(await page.evaluate(`localStorage.getItem(${record})`), '0|z/ x.^|1234,60000,3888');
    assert.match(await page.text(), /60,000/);
    await page.evaluate(`localStorage.setItem(${record}, '0|z/ x.^|' + '1'.repeat(500))`);
    await page.load();
    await page.shows(/Stored records were unreadable/);
    await page.shows(fresh);
    console.log('Descending scores, denied reads without data loss and oversized record recovery passed');
    return record;
}

async function checkFailures(page, record) {
    await page.evaluate(`localStorage.setItem('unrelated', 'keep'); localStorage.setItem(${record}, 'invalid records')`);
    const blocked = await page('Page.addScriptToEvaluateOnNewDocument', {
        source: "Storage.prototype.setItem = () => { throw new DOMException('Blocked storage', 'SecurityError'); };",
    });
    await page.load();
    await page.shows(/Stored records were unreadable/);
    await click(page, 'Mute');
    await page.shows(/Could not save records/);
    assert.equal(await page.evaluate(`localStorage.getItem(${record})`), 'invalid records');
    await page.evaluate(`localStorage.removeItem(${record})`);
    await page.load();
    await page.shows(/Storage unavailable/);
    await press(page, 'Space', 20);
    await page.shows(scored);
    await page('Page.removeScriptToEvaluateOnNewDocument', blocked);
    const noAudio = await page('Page.addScriptToEvaluateOnNewDocument', {
        source: 'window.AudioContext = undefined; window.webkitAudioContext = undefined;',
    });
    await page.load();
    await page.shows(/Sound\s+unavailable/);
    await press(page, 'Space', 20);
    await page.shows(scored);
    assert.equal(await page.evaluate("localStorage.getItem('unrelated')"), 'keep');
    await page('Page.removeScriptToEvaluateOnNewDocument', noAudio);
    await page('Network.setCacheDisabled', { cacheDisabled: true });
    await page('Network.setBlockedURLs', { urls: ['*/pinball/*.wasm'] });
    await page('Page.reload', { ignoreCache: true });
    await page.wait("document.querySelector('#status')?.innerText.includes('This app could not be loaded')");
    await page.wait("document.querySelector('#status')?.innerText.includes('Reload')");
    await page('Network.setBlockedURLs', { urls: [] });
    await page.load();
    await expectBats(page, 'dd');
    console.log('Bad records, denied writes, missing audio, blocked Wasm and reload recovery passed');
}

async function smoke() {
    const game = await newPage();
    await checkKeyboard(game);
    await checkGuideAndNudges(game);
    await checkResize(game);
    await checkCatchAndFlip(game, false);
    const score = await offlineGame(game, false);
    await game.close();
    const records = await newPage();
    await checkRecords(records, score);
    const record = await checkRecordOrder(records);
    await checkFailures(records, record);
    await checkVisibility(records);
    await records.close();
}

try {
    if (process.argv.at(-1).startsWith('--timing')) {
        const { measure } = await import('./measure.mjs');
        await measure(process.argv.includes('--timing-touch'));
    } else if (process.argv.at(-1).startsWith('--missions')) {
        const { checkMissions } = await import('./check_missions.mjs');
        await checkMissions(process.argv.at(-1));
    } else if (process.argv.includes('--pads-touch')) {
        const { checkPads } = await import('./check_pads.mjs');
        await checkPads();
    } else if (process.argv.includes('--touch')) {
        const { checkTouch } = await import('./check_touch.mjs');
        await checkTouch();
    } else {
        await smoke();
    }
    checkRequests();
    console.log('All game requests stayed under /pinball/');
} finally {
    await closeBrowser();
}
