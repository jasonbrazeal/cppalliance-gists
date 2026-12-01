---
name: caller
description: Uses shared functions and snippets from the packlib Pack's prelude.
runvil: 0
uses: [packlib]
---

## Main

```lua
local slug = packlib.slug('Frame Allocation in C++')
local list = packlib.bullets({ 'one', 'two' })
return slug .. '\n\n' .. list .. '\n\n' .. packlib.house_style
```
