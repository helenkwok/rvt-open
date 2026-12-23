- **pnpm 12.30.1 for the viewer.** pnpm 12.0.0 up to 12.9.x could write
  files outside its global virtual store when a dependency's manifest gave
  a version holding a path (GHSA-jg5c-8mvg-5wph, fixed in 12.10.0). The
  viewer's `packageManager`, its lockfile's own pnpm entry, and the CI and
  Pages jobs that install the viewer move from 12.6.0 to 12.30.1. The
  viewer's dependencies are unchanged.
