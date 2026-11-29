// Selo's JIT driver (MIT). Serves the iOS 26 JIT protocol for one process:
// the app stops at `brk #0xf00d` with a command in x16 (0 detach, 1 prepare
// the region x0/x1 and answer its address in x0, 2 run the script of x1
// bytes at x0), or at an older `brk` (0x68 a script, 0x69 an error answer).
// Global names follow the scripts apps send (`commands`, `legacyCommands`,
// `tid`, `pc`, `x0`, `x1`, `x16`, the hex helpers), so a script an app sends
// can add its own handlers.

const CMD_DETACH = 0;
const CMD_PREPARE_REGION = 1;
const CMD_NEW_BREAKPOINTS = 2;

let tid = null;
let pc = 0n;
let x0 = 0n;
let x1 = 0n;
let x16 = 0n;
let detached = false;
let continuesWithSignal = true;

function log_verbose(message) {
    log(message);
}

/// Bytes in hex, least significant first, as a BigInt.
function littleEndianHexStringToNumber(hex) {
    let n = 0n;
    for (let i = hex.length - 2; i >= 0; i -= 2) {
        n = (n << 8n) | BigInt(parseInt(hex.substr(i, 2), 16));
    }
    return n;
}

/// A number as 8 bytes in hex, least significant first.
function numberToLittleEndianHexString(value) {
    let v = BigInt(value);
    let out = "";
    for (let i = 0; i < 8; i++) {
        out += Number(v & 0xffn).toString(16).padStart(2, "0");
        v >>= 8n;
    }
    return out;
}

function littleEndianHexToU32(hex) {
    return Number(littleEndianHexStringToNumber(hex.slice(0, 8)));
}

function extractBrkImmediate(instruction) {
    return (instruction >>> 5) & 0xffff;
}

function hexToAscii(hex) {
    let out = "";
    for (let i = 0; i + 1 < hex.length; i += 2) {
        out += String.fromCharCode(parseInt(hex.substr(i, 2), 16));
    }
    return out;
}

/// Runs a script in the global scope (it sees and changes these globals).
function runScriptAndCapture(text) {
    try {
        return { ok: true, value: (0, eval)(text) };
    } catch (e) {
        return { ok: false, name: e.name, message: e.message, stack: e.stack };
    }
}

function register(stop, number) {
    const m = new RegExp(`(?:^|;)${number}:([0-9a-f]{16});`).exec(stop);
    return m ? littleEndianHexStringToNumber(m[1]) : null;
}

function JIT26Detach() {
    send_command("D");
    detached = true;
}

function JIT26PrepareRegion() {
    let address = x0;
    if (address === 0n) {
        const reply = send_command(`_M${x1.toString(16)},rx`).trim();
        if (!/^[0-9a-f]+$/i.test(reply)) {
            log(`no executable memory: ${reply}`);
            return;
        }
        address = BigInt(`0x${reply}`);
    }
    prepare_memory_region(address, x1);
    send_command(`P0=${numberToLittleEndianHexString(address)};thread:${tid};`);
    log(`region ready at 0x${address.toString(16)} (${x1} bytes)`);
}

function JIT26NewBreakpoints() {
    const text = hexToAscii(send_command(`m${x0.toString(16)},${x1.toString(16)}`));
    const result = runScriptAndCapture(text);
    log(result.ok ? "the app's script ran" : `the app's script failed: ${result.name}: ${result.message}`);
}

function JIT26HandleBrk0x69() {
    send_command(`P0=${numberToLittleEndianHexString(0xE0000069n)};thread:${tid};`);
}

function JIT26HandleBrk0xf00d() {
    const command = commands[Number(x16)];
    if (command) {
        command();
    } else {
        log(`command ${x16} is not known`);
    }
}

const commands = {
    [CMD_DETACH]: JIT26Detach,
    [CMD_PREPARE_REGION]: JIT26PrepareRegion,
    [CMD_NEW_BREAKPOINTS]: JIT26NewBreakpoints,
};

const legacyCommands = {
    [0x68]: JIT26NewBreakpoints,
    [0x69]: JIT26HandleBrk0x69,
    [0xf00d]: JIT26HandleBrk0xf00d,
};

const pid = get_pid();
const attached = send_command(`vAttach;${pid.toString(16)}`);
if (attached.startsWith("E")) {
    throw new Error(`debugserver could not attach to ${pid} (${attached})`);
}
log(`attached to ${pid}`);

let stop = send_command("c");
while (!detached) {
    if (/^[WX]/.test(stop)) {
        log("the app quit");
        break;
    }
    const thread = /T[0-9a-f]+thread:([0-9a-f]+);/.exec(stop);
    const at = register(stop, "20");
    if (!thread || at === null) {
        stop = send_command("c");
        continue;
    }
    tid = thread[1];
    pc = at;
    const instruction = littleEndianHexToU32(send_command(`m${pc.toString(16)},4`));
    if (((instruction & 0xffe0001f) >>> 0) !== 0xd4200000) {
        // Not a brk: the signal goes back to the app.
        const signal = /^T([0-9a-f]{2})/.exec(stop);
        stop = continuesWithSignal && signal ? send_command(`vCont;S${signal[1]}:${tid}`) : send_command("c");
        continue;
    }
    const immediate = extractBrkImmediate(instruction);
    const handler = legacyCommands[immediate];
    if (handler) {
        x0 = register(stop, "00") ?? 0n;
        x1 = register(stop, "01") ?? 0n;
        x16 = register(stop, "10") ?? 0n;
        send_command(`P20=${numberToLittleEndianHexString(pc + 4n)};thread:${tid};`);
        handler(stop);
    } else {
        log(`brk #0x${immediate.toString(16)} is not handled`);
    }
    if (!detached) {
        stop = send_command("c");
    }
}
