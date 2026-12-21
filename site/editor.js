import {EditorState, StateEffect, StateField, RangeSetBuilder} from "@codemirror/state";
import {Decoration, EditorView, keymap, lineNumbers, highlightActiveLine} from "@codemirror/view";
import {defaultKeymap, history, historyKeymap, isolateHistory} from "@codemirror/commands";
import {bracketMatching} from "@codemirror/language";
import {searchKeymap} from "@codemirror/search";

// The worker returns one class per UTF-16 code unit. Coalesce each run into
// a single mark, including across lines in a block comment.
const marks = ["plain", "comment", "string", "number", "macro", "system", "keyword", "operator"]
  .map(name => Decoration.mark({class: "sv-" + name}));

function decorations(colors) {
  const ranges = new RangeSetBuilder();
  for (let from = 0; from < colors.length;) {
    let to = from + 1;
    while (colors[to] === colors[from]) to++;
    if (colors[from]) ranges.add(from, to, marks[colors[from]]);
    from = to;
  }
  return ranges.finish();
}

const paint = StateEffect.define();
const syntax = StateField.define({
  create: () => Decoration.none,
  update(value, transaction) {
    for (const effect of transaction.effects) {
      if (effect.is(paint)) return decorations(effect.value);
    }
    return value.map(transaction.changes);
  },
  provide: field => EditorView.decorations.from(field),
});

export function editor(parent, onEdit) {
  const editable = Boolean(onEdit);
  const view = new EditorView({
    parent,
    extensions: [
      syntax, lineNumbers(), bracketMatching(), EditorView.lineWrapping,
      EditorState.tabSize.of(2),
      EditorState.readOnly.of(!editable),
      EditorView.editable.of(editable),
      EditorView.contentAttributes.of({
        "aria-label": editable ? "SystemVerilog input" : "Formatted SystemVerilog",
        "aria-readonly": String(!editable), tabindex: "0", spellcheck: "false",
      }),
      keymap.of([...searchKeymap, ...defaultKeymap, ...historyKeymap]),
      editable ? [history(), highlightActiveLine(), EditorView.updateListener.of(update => {
        if (update.docChanged) onEdit();
      })] : [],
    ],
  });
  return {
    text: () => view.state.doc.toString(),
    highlight(colors) {
      if (colors.length === view.state.doc.length) view.dispatch({effects: paint.of(colors)});
    },
    replace(text, colors = new Uint8Array()) {
      const top = editable ? 0 : view.scrollDOM.scrollTop;
      view.dispatch({
        changes: {from: 0, to: view.state.doc.length, insert: text},
        annotations: isolateHistory.of("full"),
        selection: {anchor: 0}, effects: paint.of(colors), scrollIntoView: false,
      });
      view.scrollDOM.scrollTop = top;
    },
    select() {
      view.dispatch({selection: {anchor: 0, head: view.state.doc.length}});
      view.focus();
    },
  };
}
