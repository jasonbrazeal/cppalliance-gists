* in a `mycustom/compaction` pack, `init.lua`:

```lua
facilities.register("compactor", "keep-recent", {
  options = { keep = { type = "integer", default = 6 } },
  run = function(messages, reason, opts)
    -- custom logic
  end,
})
```

* in `prompt.md`:

````markdown
---
name: research
runvil: 0
packs: [mycustom/compaction]
facilities:
  compactor: { use: mycustom/keep-recent, keep: 4 }
---

## Research

Find three sources on {{ args.topic }} and summarize them.

```lua
-- one of:
return models.loop()                       -- mycustom/keep-recent, keep = 4 (from frontmatter)
return models.loop("summarize")            -- engine built-in, by name
return models.loop(function(m, r) ... end) -- inline, as today
```
````

* a host can set the default compactor for every prompt it runs, which a prompt's frontmatter or a single call can still override:

```rust
RunSetup {
    facilities: facilities! { "compactor" => "mycustom/keep-recent" },
    ..RunSetup::new(recorder, broker)
}
```
