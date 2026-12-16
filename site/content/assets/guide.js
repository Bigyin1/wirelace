// Paths are relative to the installed site, including a GitHub Pages prefix.
(() => {
  const root = new URL("../", document.currentScript.src);
  const rules = window.wirelaceCatalog;
  const byId = id => document.getElementById(id);
  const symbols = new Map(rules.flatMap(rule => rule.symbols.map(key => [key, rule])));

  function ruleLink(rule) {
    const link = document.createElement("a");
    link.href = new URL(rule.url, root);
    link.textContent = rule.title;
    return link;
  }

  const normalize = value => value.toLowerCase().replace(/^fmt\./, "").replace(/[-_.]/g, " ");

  function matches(query) {
    if (symbols.has(query)) return [symbols.get(query)];
    const words = normalize(query).split(/\s+/);
    return rules.filter(rule => {
      const terms = normalize([rule.title, ...rule.terms].join(" "));
      return words.every(word => terms.includes(word));
    });
  }

  function finder(box) {
    const input = box.querySelector("input");
    const results = box.querySelector(".wl-matches");
    function search() {
      const query = input.value.trim();
      results.replaceChildren();
      if (!query) return;
      const found = matches(query);
      if (!found.length) results.textContent = "No matching rule. Try an option or a shorter phrase.";
      for (const rule of found) results.append(ruleLink(rule));
    }
    input.addEventListener("input", search);
    input.addEventListener("keydown", event => {
      if (event.key === "Enter") results.querySelector("a")?.click();
    });
    box.querySelectorAll("button").forEach(button => button.onclick = () => {
      input.value = button.textContent;
      search();
      input.focus();
    });
    box.hidden = false;
  }

  // The text index strips punctuation. Offer an exact shortcut without
  // changing the theme's input, keyboard navigation or normal search results.
  document.addEventListener("input", event => {
    const input = event.composedPath()[0];
    if (!input.matches?.('input[name="search"][role="combobox"]')) return;
    const dialog = input.closest("dialog");
    if (!dialog) return;
    dialog.querySelector("[data-wl-shortcut]")?.remove();
    const rule = symbols.get(input.value.trim());
    if (!rule) return;
    const link = ruleLink(rule);
    link.dataset.wlShortcut = "";
    link.textContent = input.value.trim() + "  →  " + rule.title;
    link.style.cssText = "display:block;padding:1em;font-weight:600;color:inherit;text-decoration:underline";
    // The dialog also contains an overlay. Place the link immediately
    // below the input row so it stays inside the visible panel.
    input.parentElement?.parentElement?.after(link);
  });

  function optionFilter(table) {
    const rows = [...table.tBodies[0].rows];
    const section = byId("wl-section");
    const query = byId("wl-filter");
    const profile = byId("wl-profile");
    const changes = byId("wl-changed");
    for (const name of new Set(rows.map(row => row.dataset.section))) {
      section.add(new Option(name, name));
    }
    function update() {
      let count = 0;
      byId("wl-active").textContent = profile.value;
      for (const row of rows) {
        const values = JSON.parse(row.dataset.values);
        const value = values[profile.value];
        row.querySelector(".wl-value").textContent = value;
        row.hidden = (section.value && section.value !== row.dataset.section)
          || (changes.checked && value === values.default)
          || !normalize(row.textContent).includes(normalize(query.value.trim()));
        if (!row.hidden) count++;
      }
      byId("wl-count").textContent = count + " of " + rows.length + " options";
    }
    byId("wl-filters").addEventListener("input", update);
    update();
  }

  document.querySelectorAll(".wl-find").forEach(finder);
  if (byId("wl-options")) optionFilter(byId("wl-options"));
  if (byId("wl-play")) import(new URL("assets/playground.js", root));
})();
