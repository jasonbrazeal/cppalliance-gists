---
name: caller
description: Uses library sections that the Host's finder splices in.
runvil: 0
require:
  - lib/strings.md
  - house-style.md
---

## Main

```lua
local strings = require '/strings'
local style = require '/house-style'
return strings.slug('Frame Allocation in C++') .. '\n\n' .. style
```
