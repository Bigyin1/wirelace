---
hide:
  - toc
---

# Try WireLace

Format one SystemVerilog file locally in your browser. The editor sends no
source to a server and saves no text in the URL or browser storage.
[Compare the profiles](profiles.md) or [look up a rule](gallery.md).

<div id="wl-play">
  <div class="wl-controls">
    <label>Example<select id="wl-sample"></select></label>
    <button id="wl-load" type="button">Load example</button>
    <label>Profile<select id="wl-preset">
      <option value="1">wirelace</option><option value="2">lowrisc</option>
      <option value="3">preserve</option><option value="4">compact</option>
      <option value="0">No profile</option>
    </select></label>
    <button id="wl-format" type="button">Format</button>
  </div>
  <div class="wl-panes">
    <div>Input<div id="wl-input"></div></div>
    <div>Output<div id="wl-output"></div></div>
  </div>
  <div class="wl-controls">
    <button id="wl-copy" type="button" disabled>Copy output</button>
    <span role="status" id="wl-status">Loading the formatter…</span>
  </div>
  <noscript>Enable JavaScript and WebAssembly to run the formatter.</noscript>
</div>

[CodeMirror](https://codemirror.net/) handles editing and search.
The WireLace lexer highlights SystemVerilog in both panes.
Press **Ctrl+Enter** or **⌘+Enter** to format. **Load example** replaces
the input. The limit is 128 KiB per file. Use the [CLI](reference.md) for
project settings, multiple files or larger designs.

[Editor licenses](assets/editor-licenses.txt)
