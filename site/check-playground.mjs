// Run from the repository root after scripts/site.sh. Compare the shipped
// Web Worker protocol with the CLI on the same sources and presets.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const assets = new URL("./build/assets/", import.meta.url);
const read = file => readFile(new URL(file, assets));
const cli = process.argv[2] ?? "target/debug/wirelace";
const sources = JSON.parse(await read("samples.json"));
const profiles = [null, "wirelace", "lowrisc", "preserve", "compact"];
const worker = {};
const wasm = await read("wirelace_web.wasm");
runInNewContext((await read("formatter.js")).toString(), {
  self: worker, TextDecoder, TextEncoder,
  fetch: async path => {
    assert.equal(path, "wirelace_web.wasm");
    return new Response(wasm);
  },
});

async function format(source, profile) {
  let result;
  worker.postMessage = message => { result = message; };
  await worker.onmessage({data: {source, profile}});
  return result;
}

const sample = "// 🙂\nmodule demo; initial $display(\"//\"); assign q = `MASK & 8'hff; endmodule";
let highlighted;
worker.postMessage = result => { highlighted = result; };
await worker.onmessage({data: {source: sample, revision: 42}});
assert.equal(highlighted.revision, 42);
assert.equal(highlighted.colors.length, sample.length);
for (const [part, color] of [["//", 1], ['"//"', 2], ["8'hff", 3], ["`MASK", 4], ["$display", 5], ["module", 6], ["&", 7]]) {
  assert.equal(highlighted.colors[sample.indexOf(part)], color, part);
}

assert.match((await format("module incomplete;", 1)).error, /module/);
assert.match((await format("é".repeat(65537), 1)).error, /128 KiB/);
for (const [id, source] of Object.entries(sources)) {
  for (const [index, profile] of profiles.entries()) {
    const config = profile ? "examples/" + profile + ".toml" : "crates/cli/src/full.toml";
    const text = execFileSync(cli, ["--config", config, "-"], {input: source, encoding: "utf8"});
    const result = await format(source, index);
    assert.equal(result.text, text, id + " / " + profile);
    assert.equal(result.colors.length, text.length);
  }
}
console.log("Browser and CLI output agree on", Object.keys(sources).length * profiles.length, "cases.");
