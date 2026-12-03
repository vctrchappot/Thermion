# Thermion Website (Astro)

Static product website for Thermion built with [Astro 5](https://astro.build/) and self-hosted Geist / Geist Mono typography, designed for zero-cost static deployment on Vercel's free tier.

## Pages

- `/` — Product landing page (`src/pages/index.astro`)
- `/download` — Official Windows downloads, copyable SHA-256 checksums, verification stepper, and tabbed build-from-source (`src/pages/download.astro`)
- `/privacy` — Source-verified privacy policy with sticky scroll-spy TOC (`src/pages/privacy.astro`)
- `/code-signing` — SignPath Foundation-aligned code signing policy (`src/pages/code-signing.astro`)
- `/404` — Not found page (`src/pages/404.astro`)

## Develop & Build

```sh
cd website
npm ci
npm run dev      # http://localhost:4173
npm run build    # astro check && astro build -> dist/
npm run preview  # preview production dist/
```

## Deploy on Vercel (free tier)

1. Import `https://github.com/vctrchappot/Thermion` in Vercel.
2. Set **Root Directory** to `website`.
3. Vercel automatically detects **Astro** (`Build Command: npm run build`, `Output Directory: dist`).
4. Before submitting to SignPath Foundation, set `contactEmail` in `src/data/site.ts` (currently `null`, omitted cleanly from production output).
