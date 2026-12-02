---
name: strings
description: String helpers and shared prose for other prompts to import.
runvil: 0
---

## About

```lua
return 'strings.md holds shared helpers; import it with require'
```

## House style

Write plainly. Cite paper numbers.

## lib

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
