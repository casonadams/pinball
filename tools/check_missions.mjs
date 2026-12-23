// Exercise a promotion and Science on the packaged page. Only CDP clocks and
// normal player inputs are controlled. Read the HUD and the painted arms.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';
import { newPage } from './chrome.mjs';
import {
    aboveFlippers, ballAtHinge, catchLights, click, cueLights, expectBats, flipperPixels, greenExit, key, leftTip, liveCanvas,
    missionLights, orbitRing, point, shotMarks, touch, upperPlay,
} from './play.mjs';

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

async function input(page, pending, hz = 120) {
    // A touch can arrive after the compositor's current frame. Keep the
    // virtual clock running until Chrome acknowledges this same input.
    await delay(25);
    const delivered = pending.then(() => true);
    for (let frame = 0; frame < 6; frame++) {
        await advance(page, hz);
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
    const left = opening.aim === 'left';
    assert.equal(await page.evaluate(catchLights), left ? '10' : '01');
    await input(page, hold('launch', false));
    // Put subsequent inputs in the middle of a 120 Hz step. Right on a
    // boundary the browser's rounded clock can turn a 61-tick roll into 62.
    await advance(page, 240);
    if (!opening.aim) await input(page, hold('right', true));
    const hud = left ? await until(page, /LEFT CATCH|Release, then flip on blue/)
        : await catchRight(page);
    assert.equal(await page.evaluate(flipperPixels), left ? 'ud' : 'du', hud);
    assert.ok(hud.includes(opening.name) && hud.includes('Shoot the blue ramp to start'), hud);
}

async function lowerArm(page, hold, side, frames) {
    for (let i = 0; i < 8; i++) await advance(page);
    const lower = hold(side, false);
    await delay(25);
    for (let i = 0; i < frames; i++) await advance(page, 60);
    await lower;
}

async function roll(page, hold, shot) {
    const side = ['hyper', 'leftRamp'].includes(shot) ? 'left' : 'right';
    // From a settled catch, release for the same 64 or 81 ticks as the
    // player guide. Waiting for a particular pixel to repaint can cost
    // another frame before the next touch reaches the browser.
    const ramp = ['ramp', 'leftRamp'].includes(shot);
    await lowerArm(page, hold, side, ramp ? 32 : 40);
    if (!ramp) await advance(page, 120);
    assert.equal(await page.evaluate(flipperPixels), 'dd');
    assert.ok(await page.evaluate(shotMarks[shot]), `Ball missed the ${shot} mark`);
    await input(page, hold(side, true));
}

async function pocketReturn(page, hold) {
    await select(page, hold, openings[1]);
    assert.equal(await page.evaluate(greenExit), false);
    // A short backhand into 2 spends the replay light on 3.
    await lowerArm(page, hold, 'right', 20);
    await input(page, hold('right', true));
    const cue = await until(page, /Pocket 3 exit · Hold left to catch/);
    assert.match(cue, /24,?250/);
    assert.equal(await page.evaluate(greenExit), true);
    await input(page, hold('left', true));
    await input(page, hold('right', false));
    const left = /LEFT CATCH|Release, then flip on blue/;
    await until(page, left);
    assert.equal(await page.evaluate(flipperPixels), 'ud');
    assert.equal(await page.evaluate(greenExit), false);

    // A soft backhand reaches the Orbit lip, rolls back and can be caught
    // again. The player should still need the blue ramp to start the mission.
    await lowerArm(page, hold, 'left', 21);
    await advance(page, 120);
    await input(page, hold('left', true));
    await until(page, /Short shot · Hold left to catch/);
    assert.match(await until(page, left), /Shoot the blue ramp to start/);
    assert.equal(await page.evaluate(flipperPixels), 'ud');
    await playThroughPocket(page, hold);
    console.log('Pocket 2 to 3, opposite catch, Orbit rollback and on-the-fly return from 1 passed');
}

async function playThroughPocket(page, hold) {
    await lowerArm(page, hold, 'left', 20);
    await input(page, hold('left', true));
    await until(page, /Pocket 1 exit · Hold left to catch/);
    await input(page, hold('left', false));
    // Wait until the arm itself is clear of the tip mark on the way down.
    for (let i = 0; i < 6; i++) await advance(page);
    assert.equal(await page.evaluate(flipperPixels), 'dd');
    for (let i = 0; i < 140; i++) {
        if (await page.evaluate(leftTip)) {
            assert.match(await page.text(), /Pocket 1 exit/);
            assert.equal(await page.evaluate(aboveFlippers), false);
            await input(page, hold('left', true));
            for (let frame = 0; frame < 10; frame++) {
                await advance(page);
                if (await page.evaluate(aboveFlippers)) break;
            }
            assert.equal(await page.evaluate(aboveFlippers), true);
            const hud = await page.text();
            assert.doesNotMatch(hud, /Pocket 1 exit/);
            assert.match(hud, /Ball in play/);
            return;
        }
        await advance(page, 120);
    }
    assert.fail('Pocket 1 did not return the ball to the left tip');
}

async function shoot(page, hold, orbit) {
    await roll(page, hold, orbit ? 'orbit' : 'ramp');
    await until(page, orbit ? /Keep right held/ : /Hold (?:the right flipper|right) to catch/);
    return catchRight(page);
}

async function rampFromLeft(page, hold) {
    await roll(page, hold, 'leftRamp');
    await until(page, /Hold (?:the right flipper|right) to catch/);
    await input(page, hold('right', true));
    await input(page, hold('left', false));
    return catchRight(page);
}

async function switchToLeft(page, hold) {
    await roll(page, hold, 'ramp');
    await until(page, /Release for left/);
    await input(page, hold('right', false));
    await until(page, /Both down until/);
    assert.equal(await page.evaluate(flipperPixels), 'dd');
    await until(page, /Left return · Hold left to catch/);
    assert.equal(await page.evaluate(catchLights), '10');
    await input(page, hold('left', true));
    const caught = await until(page, /LEFT CATCH|Release, then flip on blue/);
    assert.equal(await page.evaluate(flipperPixels), 'ud');
    return caught;
}

async function crossRamp(page, hold) {
    await select(page, hold, openings[2]);
    assert.match(await page.text(), /Tap to switch sides/);
    assert.match(await switchToLeft(page, hold), /3 ramp shots left/);
    assert.match(await rampFromLeft(page, hold), /2 ramp shots left/);
    assert.match(await switchToLeft(page, hold), /1 ramp shot left/);
    const won = await rampFromLeft(page, hold);
    assert.match(won, /Launch Training complete/);
    assert.match(won, /\+500,000/);
    console.log('Launch Training +500,000 on four alternating ramp shots');
}

async function skillReturn(page, hold) {
    await input(page, hold('right', false));
    await until(page, /Hold (?:Space )?to launch/);
    await input(page, hold('launch', true));
    await until(page, /Skill 3 · \+75,000 · Catch left/);
    assert.equal(await page.evaluate(catchLights), '10');
    await input(page, hold('launch', false));
    await until(page, /Skill shot \+75,000/);
    assert.equal(await page.evaluate(catchLights), '10');
    await input(page, hold('left', true));
    const caught = await until(page, /LEFT CATCH|Purple tip, then hold right/);
    assert.equal(await page.evaluate(flipperPixels), 'ud', caught);
    console.log('Third skill switch +75,000 and a left catch');
}

async function upperCorner(page, hold) {
    async function watch(path) {
        for (let frame = 0; frame < 112; frame++) {
            await advance(page, 60);
            if (await page.evaluate(upperPlay[path])) return;
        }
        assert.fail(`Ball missed ${path} in ${await page.text()}`);
    }
    await input(page, hold('launch', true));
    await until(page, /Charge 100%/);
    for (const probe of Object.values(upperPlay)) assert.equal(await page.evaluate(probe), false);
    await input(page, hold('launch', false));
    await advance(page, 240);
    await input(page, hold('right', true));
    await watch('bend');
    await watch('exit');
    assert.match(await catchRight(page), /SCORE (?:×1 )?16,750 /);
    assert.equal(await page.evaluate(ballAtHinge), '01');

    // The regular plunge lit the top red plate. Shoot the lower and
    // middle plates from opposite catches without using the ramp.
    for (const [side, other, ticks, plate, score] of [
        ['right', 'left', 48, 'lowRed', /21,000/],
        ['left', 'right', 75, 'lowTip', /22,750/],
        ['right', 'left', 49, 'middleRed', /27,500/],
        ['left', 'right', 73, 'highRed', /36,250/],
    ]) {
        await lowerArm(page, hold, side, Math.floor(ticks / 2));
        if (ticks % 2) await advance(page, 120);
        // Give the browser the same frame to deliver the press as the
        // release. A half frame less can turn a middle hit into a top hit.
        await input(page, hold(side, true), 60);
        await watch(plate);
        await input(page, hold(other, true));
        // Short screens show the next shot in place of the catch heading.
        // Check the ball itself because both arms are up at this point.
        const prompt = new RegExp(other.toUpperCase() + ' (CATCH|FLIPPER)|Release, then flip on blue');
        const caught = await until(page, prompt);
        assert.equal(await page.evaluate(ballAtHinge), other === 'left' ? '10' : '01');
        assert.match(caught, score);
        assert.match(caught, /Re-entry Training/);
        assert.equal(await page.evaluate(flipperPixels), 'uu');
        await input(page, hold(side, false));
    }
    console.log('Full plunge around the bend, four red corner shots and opposite catches passed');
}

async function shortRamps(page, hold) {
    await select(page, hold, openings[1]);
    for (const arm of ['right', 'left']) {
        // At tick 61 the ball nearly reaches the crest. This single-tick
        // check uses keys so the browser cannot round up to the next frame.
        const left = arm === 'right';
        const other = left ? 'left' : 'right';
        await lowerArm(page, hold, arm, 30);
        await advance(page, 120);
        await input(page, hold(arm, true));
        await until(page, new RegExp(`Short shot · Hold ${other} to catch`));
        assert.equal(await page.evaluate(catchLights), left ? '10' : '01');
        await input(page, hold(other, true));
        await input(page, hold(arm, false));
        const caught = await until(page, left ? /LEFT CATCH/ : /RIGHT CATCH/);
        assert.match(caught, /Shoot the blue ramp to start/);
        assert.equal(await page.evaluate(flipperPixels), left ? 'ud' : 'du');
    }
    console.log('Both short ramp shots rolled back to a catch on the opposite arm');
}

async function resumeMission(page, hold) {
    const field = () => page.evaluate(`${liveCanvas}.getBoundingClientRect().toJSON()`);
    async function checkGuide(route, progress) {
        await advance(page);
        assert.deepEqual(await page.evaluate(missionLights), {
            ramp: route === 'ramp', orbit: route === 'orbit', label: !!route, progress,
        });
    }
    await select(page, hold, openings[1]);
    await checkGuide('ramp', 0);
    const before = await field();
    assert.match(await shoot(page, hold, false), /3 upper lanes left/);
    await checkGuide('orbit', 0);
    assert.match(await shoot(page, hold, true), /2 upper lanes left/);
    await checkGuide('orbit', 1);
    await input(page, hold('right', false));
    await until(page, /reaches the gold ring/);
    await checkGuide(null, 1);
    assert.equal(await page.evaluate(orbitRing), true);
    const drained = await until(page, /Mission continues/);
    assert.match(drained, /Ball 2\/3/);
    assert.match(drained, /Re-entry Training.*2 upper lanes left/);
    await checkGuide(null, 1);
    assert.equal(await page.evaluate(orbitRing), false);

    await input(page, hold('launch', true));
    const charging = await until(page, /Charge 100%/);
    assert.match(charging, /Release to continue/);
    assert.doesNotMatch(charging, /Aim ·|Target Practice|Launch Training/);
    await checkGuide(null, 1);
    await input(page, hold('launch', false));
    await input(page, hold('right', true));
    // This launch crosses a real upper lane. One Orbit now finishes it.
    assert.match(await catchRight(page), /1 upper lane left/);
    await checkGuide('orbit', 2);
    const won = await shoot(page, hold, true);
    assert.match(won, /Re-entry Training complete/);
    assert.match(won, /\+500,000/);
    assert.match(won, /Cadet 6\/18/);
    assert.match(won, /Ball 2\/3/);
    assert.deepEqual(await field(), before, 'Table moved after the mission award');
    console.log('Ramp and Orbit guides, drain, saved progress and +500,000 on ball two passed');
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

// Keep the ball in a real catch while the tank runs down. The game caps
// catch-up at 50 ms per frame, so use that step until the last third.
async function fuelHint(page, hint) {
    for (let frame = 0; frame < 600; frame++) {
        await advance(page, 20);
        if (frame % 5 !== 0) continue;
        const hud = (await page.text()).replace(/\s+/g, ' ');
        if (hint.test(hud)) {
            assert.match(hud, /fuel 11s/i);
            assert.match(hud, /Re-entry Training/);
            return hud;
        }
    }
    assert.fail(`No refill shot for ${hint} in ${await page.text()}`);
}

async function checkCue(page, target, steady) {
    // Check one full cycle with the ball caught. The mission glow
    // gives way to fuel and returns to the next shot after a refill.
    const samples = [];
    for (let frame = 0; frame < 32; frame++) {
        await advance(page, 20);
        if (frame % 3) continue;
        const lights = await page.evaluate(cueLights);
        assert.equal(lights.strip, 0, 'The old fuel strip is competing with the ramp');
        assert.ok(lights.face > 45, 'No green spinner on the crest');
        for (const other of ['ramp', 'orbit', 'fuel']) {
            if (other !== target) assert.equal(lights[other], 0, 'Unexpected pulse at ' + other);
        }
        samples.push(lights[target]);
    }
    const range = Math.max(...samples) - Math.min(...samples);
    assert.ok(Math.max(...samples) > 65, 'Missing cue at ' + target);
    assert.ok(steady ? range <= 2 : range > 65, target + ' brightness ' + samples);
}

async function spinner(page, steady) {
    // Once the ball is off the blade, its face narrows and widens as
    // the spindle coasts. With reduced motion the bolt stays face-on.
    const areas = [];
    for (let i = 0; i < 24; i++) {
        await advance(page);
        if (i > 5) areas.push((await page.evaluate(cueLights)).face);
    }
    const span = Math.max(...areas) - Math.min(...areas);
    assert.ok(steady ? span < 10 : span > 45, 'Spinner blade areas ' + areas);
}

async function tapExit(page, hold, orbit) {
    const arm = orbit ? 'right' : 'left';
    await roll(page, hold, orbit ? 'orbit' : 'hyper');
    await until(page, orbit ? /Keep right held/ : /Hold right to switch/);
    await input(page, hold(arm, false));
    await until(page, orbit ? /Both down until Orbit/ : /Both down until Hyper/);
    assert.equal(await page.evaluate(flipperPixels), 'dd');
    await until(page, orbit ? /Far lanes · Hold right/ : /Left hazards · Hold left/);
    assert.equal(await page.evaluate(catchLights), orbit ? '01' : '10');
    await input(page, hold(arm, true));
    return until(page, orbit ? /RIGHT CATCH|Release, then flip at the green tip/
        : /LEFT CATCH|Purple tip, then hold right/);
}

async function refillMap(page, mobile) {
    // A tap sends two separate compositor events. Give each one its own
    // acknowledgement while the virtual clock is paused between frames.
    async function open(label) {
        if (!mobile) return input(page, click(page, label));
        await input(page, touch(page, 'touchStart', await point(page, label)), 60);
        await input(page, touch(page, 'touchEnd'), 60);
    }
    await open(mobile ? 'Menu' : 'How to play');
    await until(page, /Shot map/);
    await open('Shot map');
    const ramp = /Launch ramp Flip at 533 ms/;
    assert.match(await until(page, ramp), /green spinner for a full tank/);
    await open('Left catch');
    await until(page, ramp);
    // Only the left sequence has a short climb just before the ramp.
    await open('Earlier flip');
    await until(page, /Short ramp Flip at 508 ms/);
    await open('Back to table');
    assert.match(await until(page, /Resume/), /fuel 11s/i);
}

async function refuel(page, hold, mobile) {
    const steady = !mobile;
    await select(page, hold, openings[1]);
    await checkCue(page, 'ramp', steady);
    const blue = /Flip on blue\. The ramp spinner fills the tank/;
    await fuelHint(page, blue);
    await checkCue(page, 'fuel', steady);
    await roll(page, hold, 'ramp');
    await until(page, /Clear the crest for a full tank/);
    const start = await until(page, /Tank full · Hold right to catch/);
    assert.match(start, /fuel 33s/i);
    assert.match(start, /3 upper lanes left/);
    assert.equal(await page.evaluate(flipperPixels), 'du');
    await spinner(page, steady);
    await catchRight(page);
    await checkCue(page, 'orbit', steady);
    // Orbit with both down reaches two actual lanes. Use the existing
    // multiplier gate to set up a left catch without finishing the mission.
    assert.match(await tapExit(page, hold, true), /1 upper lane left/);
    await roll(page, hold, 'orbit');
    await until(page, /Keep right held/);
    await input(page, hold('left', true));
    await until(page, /LEFT CATCH|Purple tip, then hold right/);
    await input(page, hold('right', false));
    assert.match(await tapExit(page, hold, false), /1 upper lane left/);
    const low = await fuelHint(page, blue);
    assert.match(low, /1 upper lane left/);
    await checkCue(page, 'fuel', steady);
    await roll(page, hold, 'leftRamp');
    await until(page, /Clear the crest for a full tank/);
    const crest = await until(page, /Tank full · Hold right to catch/);
    assert.match(crest, /fuel 33s/i);
    assert.equal(await page.evaluate(flipperPixels), 'ud');
    await input(page, hold('right', true));
    await input(page, hold('left', false));
    const caught = await catchRight(page);
    assert.match(caught, /1 upper lane left/);
    assert.match(caught, /fuel 3[0-3]s/i);
    await fuelHint(page, blue);
    await input(page, hold('right', false));
    await refillMap(page, mobile);
    console.log('Made ramp from each hand, full fuel before changing hands, both tap exits, refill map and ' +
        (steady ? 'steady cues' : 'moving spinner') + ' passed');
}

// Switch the return during each ride. Both arms should rise, then
// dropping one finger must leave the ball caught on the other arm.
async function transfer(page, hold, shot) {
    const fuel = shot === 'hyper';
    await roll(page, hold, shot);
    await until(page, fuel ? /Hold right (to switch|to refuel|for the bonus)/ : /Hold left at the crest/);
    await input(page, hold(fuel ? 'right' : 'left', true));
    const caught = await until(page, fuel
        ? /RIGHT CATCH|Release, then flip|Flip on blue|Green tip, then hold left/
        : /LEFT CATCH|Purple tip, then hold right/);
    assert.equal(await page.evaluate(flipperPixels), 'uu', caught);
    if (fuel) assert.match(caught, /fuel 3[0-3]s/i);
    const remaining = fuel ? 'du' : 'ud';
    await input(page, hold(fuel ? 'left' : 'right', false));
    for (let i = 0; i < 3; i++) await advance(page);
    assert.equal(await page.evaluate(flipperPixels), remaining);
    return caught;
}

async function finishScience(page, hold) {
    await switchRamp(page, hold, true);
    await transfer(page, hold, 'hyper');
    await switchRamp(page, hold, false);
    await transfer(page, hold, 'hyper');
    const active = await shoot(page, hold, false);
    assert.ok(active.includes('Science') && active.includes('9 drop targets left'), active);

    // Multiplier bank, orange mission bank, then the boosters.
    assert.match(await transfer(page, hold, 'orbit'), /6 drop targets left/);
    await transfer(page, hold, 'hyper');
    assert.match(await switchRamp(page, hold, false), /3 drop targets left/);
    await transfer(page, hold, 'hyper');
    const last = await shoot(page, hold, true);
    assert.match(last, /Science complete/);
    assert.match(last, /750,000/);
    assert.match(last, /Cadet 15\/18/);
    assert.match(last, /Ball 1\/3/);
    await input(page, hold('right', false));
    await advance(page);
    await advance(page);
    assert.equal(await page.evaluate(flipperPixels), 'dd');
    console.log('Both ramp gates, nine Science drops, +750,000 on ball one and both arms released');
}

async function continueToEnsign(page, hold) {
    const left = await transfer(page, hold, 'orbit');
    assert.match(left, /Bug Hunt/);
    assert.match(left, /×2/);
    await transfer(page, hold, 'hyper');
    const active = await shoot(page, hold, false);
    assert.ok(active.includes('Bug Hunt') && active.includes('15 targets left'), active);
    console.log('Orbit and Hyper gates, left and right catches, ×2, refuel and Bug Hunt passed');
}

async function completeOpening(page, hold, opening) {
    await select(page, hold, opening);
    let hud = opening.aim === 'left' ? await rampFromLeft(page, hold) : await shoot(page, hold, false);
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
    const phone = mode.startsWith('--missions-resume')
        ? { width: 320, height: 568, mobile }
        : { width: 390, height: 844, mobile };
    const page = await newPage(mobile ? phone : { height: 800 });
    if (mode === '--missions-corner-touch') {
        await page('Emulation.setDeviceMetricsOverride', {
            width: 390, height: 759, mobile: true, deviceScaleFactor: 2,
        });
    }
    if (mode.startsWith('--missions-fuel')) {
        await page('Emulation.setEmulatedMedia', {
            features: [{ name: 'prefers-reduced-motion', value: mobile ? 'no-preference' : 'reduce' }],
        });
    }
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
    try {
        await playMissions(page, controller(page, mobile), mode);
    } finally {
        await page.close();
    }
}

async function playMissions(page, hold, mode) {
    if (mode.startsWith('--missions-fuel')) {
        await refuel(page, hold, mode.endsWith('-touch'));
        return;
    }
    if (mode.startsWith('--missions-corner')) {
        await upperCorner(page, hold);
        return;
    }
    if (mode === '--missions-rollbacks') {
        await shortRamps(page, hold);
        return;
    }
    if (mode.startsWith('--missions-cross')) {
        await crossRamp(page, hold);
        await skillReturn(page, hold);
        return;
    }
    if (mode.startsWith('--missions-resume')) {
        await resumeMission(page, hold);
        return;
    }
    if (mode.startsWith('--missions-pockets')) {
        await pocketReturn(page, hold);
        return;
    }
    if (mode.startsWith('--missions-science')) {
        await completeOpening(page, hold, openings[0]);
        await finishScience(page, hold);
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
}
