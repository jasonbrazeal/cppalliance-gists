---
name: caller
description: Imports strings.md and uses its functions and sections.
runvil: 0
require:
  - strings.md
---

## Main

```lua
local strlib = require 'strings.md'
local style = strlib.section('/House style')
return strlib.slug('Frame Allocation in C++') .. '\n\n' .. style
```
