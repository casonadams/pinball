// Exercise a promotion and Science on the packaged page. Only CDP clocks and
// normal player inputs are controlled. Read the HUD and the painted arms.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { newPage } from './chrome.mjs';
import { expectBats, flipperPixels, key, point, shotMarks, touch } from './play.mjs';

const openings = [
    { name: 'Target Practice', aim: 'left', counts: [8, 3], goal: 'bumper hits', rank: 'Cadet 6/18' },
    { name: 'Re-entry Training', counts: [3, 2, 1], goal: 'upper lanes', rank: 'Cadet 12/18' },
    { name: 'Launch Training', aim: 'right', counts: [3, 2, 1], goal: 'ramp shots', rank: 'Ensign 0/18' },
];

function controller(page, mobile) {
    const controls = {
        left: ['KeyZ', 'Left flipper', 7],
        right: ['Slash', 'Right flipper', 12],
        launch: ['Space', 'Hold to launch', 17],
    };
    const fingers = new Map();
    return async (name, down) => {
        const [code, label, id] = controls[name];
        if (!mobile) return key(page, code, down ? 'rawKeyDown' : 'keyUp');
        if (down) {
            fingers.set(name, await point(page, label, id));
            return touch(page, 'touchStart', ...fingers.values());
        }
        const lifted = fingers.get(name);
        fingers.delete(name);
        return fingers.size ? touch(page, 'touchEnd', lifted) : touch(page, 'touchEnd');
    };
}

// The browser still composites in wall time. Give each input a frame
// before advancing the next fraction of the roll down the flipper face.
async function advance(page, hz = 30) {
    await page('Emulation.setVirtualTimePolicy', { policy: 'advance', budget: 1000 / hz });
    await delay(24);
}

async function until(page, pattern) {
    let text;
    for (let frame = 0; frame < 240; frame++) {
        await advance(page);
        text = (await page.text()).replace(/\s+/g, ' ');
        if (pattern.test(text)) return text;
    }
    assert.fail(`Did not see ${pattern} in ${text}`);
}

async function input(page, pending) {
    // A touch can arrive after the compositor's current frame. Keep the
    // virtual clock running until Chrome acknowledges this same input.
    await delay(25);
    const delivered = pending.then(() => true);
    for (let frame = 0; frame < 6; frame++) {
        await advance(page, 120);
        if (await Promise.race([delivered, delay(10, false)])) return;
    }
    assert.fail('No input acknowledgement in six frames');
}

async function catchRight(page, arms = 'du') {
    const hud = await until(page, /RIGHT CATCH|Release, then flip|Flip on blue|Green tip, then hold left/);
    assert.equal(await page.evaluate(flipperPixels), arms, hud);
    return hud;
}

async function select(page, hold, opening) {
    await input(page, hold('launch', true));
    await until(page, /Charge 100%/);
    if (opening.aim) await input(page, hold(opening.aim, true));
    await until(page, new RegExp(`Aim · ${opening.name}`));
    await input(page, hold('launch', false));
    if (opening.aim === 'left') await input(page, hold('left', false));
    if (opening.aim !== 'right') await input(page, hold('right', true));
    const hud = await catchRight(page);
    assert.ok(hud.includes(opening.name) && hud.includes('Shoot the blue ramp to start'), hud);
}

async function roll(page, hold, shot) {
    for (let i = 0; i < 8; i++) await advance(page);
    const side = shot === 'hyper' ? 'left' : 'right';
    const lower = hold(side, false);
    await delay(25);
    // Let the arm lower and the ball approach the mark. Watch its actual
    // position for the press, since Chrome can coalesce rendering frames.
    const approach = shot === 'ramp' ? 15 : 25;
    for (let i = 0; i < approach; i++) await advance(page, 60);
    await lower;
    for (let i = 0; i < 42; i++) {
        if (await page.evaluate(shotMarks[shot])) {
            assert.equal(await page.evaluate(flipperPixels), 'dd');
            return input(page, hold(side, true));
        }
        await advance(page, 120);
    }
    assert.fail(`Ball never reached the ${shot} mark`);
}

async function shoot(page, hold, orbit) {
    await roll(page, hold, orbit ? 'orbit' : 'ramp');
    await until(page, orbit ? /Keep right held/ : /Hold (?:the right flipper|right) to catch/);
    return catchRight(page);
}

async function switchRamp(page, hold, both) {
    await roll(page, hold, 'ramp');
    await until(page, /Hold (?:the right flipper|right) to catch|Hold left alone for orange/);
    await input(page, hold('left', true));
    if (!both) await input(page, hold('right', false));
    await until(page, both ? /Red hazards/ : /Orange targets/);
    const left = await until(page, /LEFT CATCH|Purple tip, then hold right|Release, then flip on blue/);
    assert.equal(await page.evaluate(flipperPixels), both ? 'uu' : 'ud', left);
    if (both) {
        assert.match(left, /fuel 3[0-3]s/i);
        await input(page, hold('right', false));
    } else {
        assert.match(left, /Science/);
    }
    return left;
}

async function refuel(page, hold) {
    await roll(page, hold, 'hyper');
    await until(page, /Hold right to refuel/);
    await input(page, hold('right', true));
    const right = await catchRight(page, 'uu');
    assert.match(right, /fuel 3[0-3]s/i);
    await input(page, hold('left', false));
}

async function finishScience(page, hold) {
    await switchRamp(page, hold, true);
    await refuel(page, hold);
    await switchRamp(page, hold, false);
    await refuel(page, hold);
    const active = await shoot(page, hold, false);
    assert.ok(active.includes('Science') && active.includes('9 drop targets left'), active);

    // Take the two different Orbit exits, then use the cleared targets
    // to reach the back row twice from the orange exit.
    await roll(page, hold, 'orbit');
    await until(page, /Hold left at the crest/);
    await input(page, hold('left', true));
    assert.match(await catchRight(page, 'uu'), /4 drop targets left/);
    await input(page, hold('left', false));
    assert.match(await shoot(page, hold, true), /3 drop targets left/);
    assert.match(await switchRamp(page, hold, false), /2 drop targets left/);
    await refuel(page, hold);
    const last = await switchRamp(page, hold, false);
    assert.match(last, /Science complete/);
    assert.match(last, /750,000/);
    assert.match(last, /Cadet 15\/18/);
    assert.match(last, /Ball 1\/3/);
    await input(page, hold('left', false));
    await advance(page);
    await advance(page);
    assert.equal(await page.evaluate(flipperPixels), 'dd');
    console.log('Both ramp gates, nine Science drops, +750,000 on ball one and both arms released');
}

async function continueToEnsign(page, hold) {
    // Switch the return during each ride. Both arms should rise, then
    // dropping one finger must leave the ball caught on the other arm.
    await roll(page, hold, 'orbit');
    await until(page, /Hold left at the crest/);
    await input(page, hold('left', true));
    const left = await until(page, /LEFT CATCH|Purple tip, then hold right/);
    assert.equal(await page.evaluate(flipperPixels), 'uu', left);
    assert.match(left, /Bug Hunt/);
    assert.match(left, /×2/);
    await input(page, hold('right', false));
    await refuel(page, hold);
    const active = await shoot(page, hold, false);
    assert.ok(active.includes('Bug Hunt') && active.includes('15 targets left'), active);
    console.log('Orbit and Hyper gates, left and right catches, ×2, refuel and Bug Hunt passed');
}

async function completeOpening(page, hold, opening) {
    await select(page, hold, opening);
    let hud = await shoot(page, hold, false);
    for (const n of opening.counts) {
        const goal = n === 1 ? opening.goal.slice(0, -1) : opening.goal;
        assert.ok(hud.includes(`${n} ${goal} left`), hud);
        hud = await shoot(page, hold, opening.goal !== 'ramp shots');
    }
    assert.ok(hud.includes(opening.name + ' complete') && hud.includes('+500,000'), hud);
    assert.ok(hud.includes(opening.rank), hud);
    console.log(`${opening.name} +500,000 · ${opening.rank}`);
}

export async function checkMissions(mode) {
    const mobile = mode.endsWith('-touch');
    console.log(`Playing with ${mobile ? 'touch' : 'keyboard'}`);
    const page = await newPage(mobile ? { width: 390, height: 844, mobile } : { height: 800 });
    await page('Page.addScriptToEvaluateOnNewDocument', {
        source: `(() => {
            const start = AudioBufferSourceNode.prototype.start;
            window.played = [];
            AudioBufferSourceNode.prototype.start = function (...args) {
                window.played.push(this.buffer.duration);
                return start.apply(this, args);
            };
        })()`,
    });
    await page.load();
    await expectBats(page, 'dd');
    await delay(350);
    await page('Emulation.setVirtualTimePolicy', { policy: 'pause' });
    const hold = controller(page, mobile);
    if (mode.startsWith('--missions-science')) {
        await completeOpening(page, hold, openings[0]);
        await finishScience(page, hold);
        await page.close();
        return;
    }
    for (const opening of openings) {
        await completeOpening(page, hold, opening);
        if (opening === openings.at(-1)) await continueToEnsign(page, hold);
        await input(page, hold('right', false));
        await until(page, /Hold (?:Space )?to launch|New game/);
    }
    assert.match(await page.text(), /New game/);
    const clips = await page.evaluate('[...new Set(window.played)]');
    assert.ok(clips.length >= 8 && clips.some(duration => duration > 1),
        `Expected distinct play sounds and a promotion fanfare, heard ${clips}`);
    console.log(`${clips.length} distinct clip lengths including the promotion fanfare`);
    await page.close();
}
