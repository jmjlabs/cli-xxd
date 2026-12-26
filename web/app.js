import init, { dump_bytes, dump_text, revert_hex } from "./pkg/cli_xxd.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const cmdBadge = document.getElementById("cmdBadge");
const colsEl = document.getElementById("colsInput");
const groupEl = document.getElementById("groupInput");
const flagP = document.getElementById("flagP");
const flagR = document.getElementById("flagR");
const inputEl = document.getElementById("inputText");
const fileInput = document.getElementById("fileInput");

let rawBytes = null;
let ready = false;

function run() {
  if (!ready) return;
  const cols = Number(colsEl.value) || 16;
  const grp = Number(groupEl.value) || 2;
  if (flagR.checked) {
    cmdBadge.textContent = flagP.checked ? "cli-xxd -r -p" : "cli-xxd -r";
    terminalEl.textContent = revert_hex(inputEl.value, flagP.checked);
    return;
  }
  cmdBadge.textContent = `cli-xxd -c ${cols} -g ${grp}${flagP.checked ? " -p" : ""}`;
  terminalEl.textContent = rawBytes
    ? dump_bytes(rawBytes, cols, grp, flagP.checked)
    : dump_text(inputEl.value, cols, grp, flagP.checked);
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    flagR.checked = false;
    if (btn.dataset.preset === "binary") {
      rawBytes = new Uint8Array([0x7f, 0x45, 0x4c, 0x46, 0x02, 0x01, 0x01, 0x00, 0xde, 0xad, 0xbe, 0xef, 0x0a]);
      inputEl.readOnly = true;
      inputEl.value = "[ELF-like binary sample — 13 bytes]";
    } else {
      rawBytes = null;
      inputEl.readOnly = false;
      inputEl.value = "Hello, cli-xxd from Rust WASM!\n";
    }
    run();
  });
}

fileInput.addEventListener("change", async (e) => {
  const file = e.target.files?.[0];
  if (!file) return;
  rawBytes = new Uint8Array(await file.arrayBuffer());
  inputEl.readOnly = true;
  inputEl.value = `[loaded ${file.name} — ${rawBytes.byteLength.toLocaleString()} bytes]`;
  flagR.checked = false;
  run();
});

inputEl.addEventListener("input", () => {
  if (rawBytes !== null) return;
  run();
});
for (const el of [colsEl, groupEl, flagP, flagR]) el.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
