-- Prelude of the `packlib` Pack. The Engine runs it in every section VM of
-- a prompt that declares `uses: [packlib]`, then seals the globals it
-- defines. The Pack id arrives as `...`.

packlib = {}

function packlib.slug(s)
  return (s:lower():gsub('%W+', '-'))
end

function packlib.trim(s)
  return (s:gsub('^%s+', ''):gsub('%s+$', ''))
end

function packlib.bullets(items)
  local lines = {}
  for i, item in ipairs(items) do
    lines[i] = '- ' .. item
  end
  return table.concat(lines, '\n')
end

packlib.house_style = [[
Write plainly. Cite paper numbers.
]]
