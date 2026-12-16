import {editor} from "./editor.js";

const field = name => document.getElementById("wl-" + name);
const status = field("status");
const picker = field("sample");
const profile = field("preset");
const copy = field("copy");
const format = field("format");
const load = field("load");
const input = editor(field("input"), changed);
const output = editor(field("output"));

let worker;
let timer;
let debounce;
let revision = 0;
let samples;

function message(text, error = false) {
  status.textContent = text;
  status.classList.toggle("wl-error", error);
}

function stop(reason) {
  clearTimeout(timer);
  worker?.terminate();
  worker = undefined;
  format.disabled = false;
  message(reason, true);
}

function getWorker() {
  if (worker) return worker;
  worker = new Worker(new URL("formatter.js", import.meta.url));
  worker.onerror = () => stop("Could not start the formatter. Try again.");
  worker.onmessage = ({data}) => {
    if (data.reset) return stop(data.error);
    if (data.revision !== undefined) {
      if (data.revision === revision && data.colors) input.highlight(data.colors);
      return;
    }
    clearTimeout(timer);
    format.disabled = false;
    if (data.request !== revision) return;
    if (data.profile !== Number(profile.value)) return run();
    if (data.error) return message(data.error, true);
    output.replace(data.text, data.colors);
    copy.disabled = !data.text;
    message("Formatted locally");
  };
  return worker;
}

function changed() {
  revision++;
  copy.disabled = true;
  output.replace("");
  message("Input changed. Press Format to update.");
  clearTimeout(debounce);
  debounce = setTimeout(() => {
    const source = input.text();
    if (source.length > 128 * 1024) {
      message("Input exceeds the 128 KiB limit.", true);
      return;
    }
    getWorker().postMessage({source, revision});
  }, 70);
}

function run() {
  if (format.disabled) return;
  format.disabled = true;
  copy.disabled = true;
  output.replace("");
  message("Formatting…");
  timer = setTimeout(() => stop("Time limit reached. Try a smaller file."), 8000);
  getWorker().postMessage({source: input.text(), profile: Number(profile.value), request: revision});
}

function loadSample() {
  if (format.disabled) stop("Loading example…");
  input.replace(samples[picker.value]);
  run();
}

format.onclick = run;
profile.onchange = run;
load.onclick = loadSample;
field("input").addEventListener("keydown", event => {
  if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
    event.preventDefault();
    event.stopPropagation();
    run();
  }
}, true);
copy.onclick = async () => {
  try {
    await navigator.clipboard.writeText(output.text());
    message("Output copied");
  } catch {
    output.select();
    message("Output selected. Use your keyboard to copy.");
  }
};

load.disabled = true;
try {
  const response = await fetch(new URL("samples.json", import.meta.url));
  samples = await response.json();
  for (const rule of window.wirelaceCatalog) picker.add(new Option(rule.title, rule.id));
  load.disabled = false;
  const id = new URLSearchParams(location.search).get("sample");
  picker.value = Object.hasOwn(samples, id) ? id : "bridge";
  if (!input.text()) loadSample();
} catch {
  message("Examples unavailable. Paste your own source.", true);
}
