// A dedicated instance keeps both lexing and formatting off the UI thread.
const wasm = fetch("wirelace_web.wasm")
  .then(response => response.arrayBuffer())
  .then(bytes => WebAssembly.instantiate(bytes))
  .then(({ instance }) => instance.exports);

function write(api, bytes) {
  const start = api.prepare(bytes.length);
  new Uint8Array(api.memory.buffer, start, bytes.length).set(bytes);
}

function result(api, length) {
  // A call may grow memory and invalidate previous views.
  return new Uint8Array(api.memory.buffer, api.result_ptr(), length);
}

self.onmessage = async ({ data: {source, request, profile} }) => {
  try {
    const bytes = new TextEncoder().encode(source);
    if (bytes.length > 128 * 1024) {
      self.postMessage({request, error: "Input exceeds the 128 KiB limit."});
      return;
    }
    const api = await wasm;
    // Highlighting replaces the shared buffer. Restore the input before formatting.
    write(api, bytes);
    const inputColors = result(api, api.highlight()).slice();
    write(api, bytes);
    const length = api.run(profile);
    const text = new TextDecoder().decode(result(api, Math.abs(length)));
    if (length < 0) {
      self.postMessage({request, inputColors, error: text}, [inputColors.buffer]);
      return;
    }
    const colors = result(api, api.highlight()).slice();
    self.postMessage({request, inputColors, text, colors}, [inputColors.buffer, colors.buffer]);
  } catch (error) {
    self.postMessage({request, error: error.message, reset: true});
  }
};
