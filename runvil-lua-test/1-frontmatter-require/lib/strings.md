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
