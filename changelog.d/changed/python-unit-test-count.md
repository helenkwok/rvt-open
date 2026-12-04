- **The unit-test count covers Python too.** CI now also fails when a
  tracked `.py` file outside the top-level `tests/` folder gains a test
  (a `def test...` or `async def test...`, as unittest and pytest collect
  them); none is held today, so the list stays at 412 Rust tests in 68
  files. Paths are read NUL-separated, so a folder name with a space no
  longer breaks the count.
