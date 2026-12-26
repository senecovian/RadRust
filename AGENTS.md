# Driving RadRust from an agent

Use `rad-cli`; never edit `forms/*.rad.json` or `src/generated/*` by hand. `rad-cli help` lists every command.

1. `rad-cli components` then `rad-cli components wx.button` for properties and events.
2. `rad-cli new ./app`
3. Write `ops.json`, then `rad-cli apply ./app MainForm ops.json`:

```json
[
  {"op":"add","kind":"wx.textctrl","name":"name_input","bounds":[24,24,200,28]},
  {"op":"add","kind":"wx.button","name":"greet_button","bounds":[24,64,104,32],"props":{"label":"Greet"}},
  {"op":"add","kind":"wx.statictext","name":"greeting","bounds":[24,112,300,24]},
  {"op":"bind","target":"greet_button","event":"click"}
]
```

4. `bind` returns the handler's file and line. Write ordinary Rust there: `ui.greeting.set_label(&format!("Hello, {}!", ui.name_input.value()));`
5. `rad-cli build ./app` returns diagnostics as JSON; `rad-cli run ./app` runs it.

All operations in one `apply` succeed or none are written. Bounds are DIPs relative to the parent.
