---
name: caller
description: Imports strings.md and uses its library and sections.
runvil: 0
prompts:
  - strings.md
---

## Main

```lua
local strings = require 'strings.md'
local strlib = strings.require('/lib')
local style = strings.section('/House style')
return strlib.slug('Frame Allocation in C++') .. '\n\n' .. style
```
