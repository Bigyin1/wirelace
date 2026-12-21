---
hide:
  - toc
  - navigation
---

# Try WireLace

Edit the input or choose an example. The preview updates automatically in your browser.

<div id="wl-play">
  <div class="wl-controls">
    <label>Example<select id="wl-sample" disabled>
      <option value="" hidden>Custom input</option>
    </select></label>
    <label>Profile<select id="wl-preset">
      <option value="1">wirelace</option><option value="2">lowrisc</option>
      <option value="3">preserve</option><option value="4">compact</option>
      <option value="0">No profile</option>
    </select></label>
    <a href="../gallery/">All examples →</a>
  </div>
  <div class="wl-panes">
    <div><div class="wl-heading">Input</div><div id="wl-input"></div></div>
    <div><div class="wl-heading">Output<button id="wl-copy" type="button" disabled>Copy output</button></div><div id="wl-output"></div></div>
  </div>
  <div id="wl-status" role="status">Loading the formatter…</div>
  <noscript>Enable JavaScript and WebAssembly to run the formatter.</noscript>
</div>

<details markdown="1">
<summary>Editor help and privacy</summary>

- Your source stays in this tab. The editor does not upload it or save it in the URL or browser storage.
- Choosing an example replaces the input. Use **Ctrl+Z** or **⌘Z** to undo.
- Long lines wrap on screen. Copying the output preserves the formatter’s line breaks.
- Use the [CLI](reference.md) for files over 128 KiB or custom settings.

[Compare profiles](profiles.md) · [CodeMirror](https://codemirror.net/) · [Editor licenses](assets/editor-licenses.txt)

</details>
