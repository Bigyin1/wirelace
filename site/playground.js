import {editor} from "./editor.js";

const field = name => document.getElementById("wl-" + name);
const status = field("status");
const picker = field("sample");
const profile = field("preset");
const copy = field("copy");
const input = editor(field("input"), () => {
  picker.value = "";
  schedule(180);
});
const output = editor(field("output"));

let worker;
let timeout;
let debounce;
let revision = 0;

function message(text, error = false) {
  status.textContent = text;
  status.classList.toggle("wl-error", error);
}

function fail(reason) {
  output.replace("");
  message(reason, true);
}

function stop(reason, request) {
  worker?.terminate();
  worker = undefined;
  finish({request, error: reason});
}

// Keep one request in flight. If a newer edit is already due, run only that edit.
function finish(data) {
  clearTimeout(timeout);
  timeout = undefined;
  if (data.request !== revision) {
    if (!debounce) run();
    return;
  }
  if (data.inputColors) input.highlight(data.inputColors);
  if (data.error) return fail(data.error);
  output.replace(data.text, data.colors);
  copy.disabled = !data.text;
  message("Formatted locally");
}

function schedule(delay = 0) {
  revision++;
  copy.disabled = true;
  clearTimeout(debounce);
  debounce = setTimeout(() => {
    debounce = undefined;
    if (!timeout) run();
  }, delay);
}

function run() {
  const request = revision;
  const source = input.text();
  if (!source) {
    output.replace("");
    return message("Enter SystemVerilog to see the result.");
  }
  if (source.length > 128 * 1024) return fail("Input exceeds the 128 KiB limit.");
  message("Formatting…");
  worker ??= new Worker(new URL("formatter.js", import.meta.url));
  worker.onmessage = ({data}) => {
    if (data.reset) stop(data.error, data.request);
    else finish(data);
  };
  worker.onerror = () => stop("Could not start the formatter. Edit to retry.", request);
  timeout = setTimeout(() => stop("Time limit reached. Try a smaller file.", request), 8000);
  worker.postMessage({source, profile: Number(profile.value), request});
}

profile.onchange = () => { if (input.text()) schedule(); };
field("input").addEventListener("keydown", event => {
  if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
    event.preventDefault();
    event.stopPropagation();
    schedule();
  }
}, true);

copy.onclick = async () => {
  const copied = revision;
  try {
    await navigator.clipboard.writeText(output.text());
    if (copied === revision) message("Output copied");
  } catch {
    if (copied !== revision) return;
    output.select();
    message("Output selected. Use your keyboard to copy.");
  }
};

try {
  const response = await fetch(new URL("samples.json", import.meta.url));
  const samples = await response.json();
  const id = new URLSearchParams(location.search).get("sample");
  const choices = window.wirelaceCatalog.filter(rule => rule.featured || rule.id === id);
  for (const rule of choices) picker.add(new Option(rule.title, rule.id));
  function loadSample(name) {
    input.replace(samples[name]);
    picker.value = name;
    schedule();
  }
  picker.onchange = () => loadSample(picker.value);
  picker.disabled = false;
  if (!revision) loadSample(choices.find(rule => rule.id === id)?.id ?? choices[0].id);
} catch {
  if (!revision) message("Examples unavailable. Paste your own source.", true);
}
