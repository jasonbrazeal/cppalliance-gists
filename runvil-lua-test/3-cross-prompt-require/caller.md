---
name: caller
description: Requires library sections from another prompt file.
runvil: 0
prompts:
  - strings.md
---

## Main

```lua
local strings = require 'strings.md:/Helpers'
local style = prompt.section('strings.md:/House style')
return strings.slug('Frame Allocation in C++') .. '\n\n' .. style
```
