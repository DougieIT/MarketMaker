# MarketMaker trading client

This React and TypeScript client simulates limit orders in the browser. You can place and cancel orders locally. Refreshing the page clears them. The chart area is reserved for future market data.

## Run locally

From the repository root, run the following commands and open the local URL printed by Vite.

```sh
cd clients
npm ci
npm run dev
```

The Rust server is optional for this preview.

## Checks

Run `npm run lint` and `npm run build` from this directory. Vite writes the production build to `dist/`.
