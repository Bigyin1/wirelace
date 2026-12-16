// A dedicated instance keeps both lexing and formatting off the UI thread.
const wasm = fetch("wirelace_web.wasm")
  .then(response => response.arrayBuffer())
  .then(bytes => WebAssembly.instantiate(bytes))
  .then(({ instance }) => instance.exports);

function write(api, source) {
  const bytes = new TextEncoder().encode(source);
  if (bytes.length > 128 * 1024) throw Error("Input exceeds the 128 KiB limit.");
  const start = api.prepare(bytes.length);
  new Uint8Array(api.memory.buffer, start, bytes.length).set(bytes);
}

function result(api, length) {
  // A call may grow memory and invalidate previous views.
  return new Uint8Array(api.memory.buffer, api.result_ptr(), length);
}

self.onmessage = async ({ data }) => {
  const {revision, request, profile} = data;
  try {
    const api = await wasm;
    write(api, data.source);
    if (revision !== undefined) {
      const colors = result(api, api.highlight()).slice();
      self.postMessage({revision, colors}, [colors.buffer]);
      return;
    }
    const length = api.run(data.profile);
    const text = new TextDecoder().decode(result(api, Math.abs(length)));
    if (length < 0) {
      self.postMessage({error: text, request, profile});
      return;
    }
    const colors = result(api, api.highlight()).slice();
    self.postMessage({text, colors, request, profile}, [colors.buffer]);
  } catch (error) {
    self.postMessage({revision, error: error.message, reset: true});
  }
};
