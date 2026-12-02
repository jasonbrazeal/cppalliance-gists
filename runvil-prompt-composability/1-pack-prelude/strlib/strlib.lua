-- Prelude of the `strlib_pack` Pack. The Engine runs it in every section VM of
-- a prompt that declares `uses: [strlib_pack]`, then seals the globals it
-- defines. A prelude cannot see `markdown` or `prompt`, so shared prose is
-- exposed as plain strings.

strlib = {}

function strlib.slug(s)
  return (s:lower():gsub('%W+', '-'))
end

function strlib.trim(s)
  return (s:gsub('^%s+', ''):gsub('%s+$', ''))
end

strlib.house_style = [[
Write plainly. Cite paper numbers.
]]
