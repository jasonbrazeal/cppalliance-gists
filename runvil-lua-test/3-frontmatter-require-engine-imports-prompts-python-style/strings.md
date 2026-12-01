---
name: strings
description: String helpers and shared prose for other prompts to require.
runvil: 0
---

## Main

```lua
return 'strings.md is a library; require its sections from another prompt'
```

## Helpers

```lua
local M = {}

function M.slug(s)
  return (s:lower():gsub('%W+', '-'))
end

function M.trim(s)
  return (s:gsub('^%s+', ''):gsub('%s+$', ''))
end

return M
```

## House style

Write plainly. Cite paper numbers.
