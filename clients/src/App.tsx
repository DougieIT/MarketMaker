import { useState } from 'react'
import './App.css'

type Order = { symbol: string; side: 'Buy' | 'Sell'; cents: number; shares: number }
const usd = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' })
const money = (cents: number) => usd.format(cents / 100)

function App() {
  const [side, setSide] = useState<Order['side']>('Buy')
  const [symbol, setSymbol] = useState('AAPL')
  const [price, setPrice] = useState('185.00')
  const [quantity, setQuantity] = useState('10')
  const [orders, setOrders] = useState<Order[]>([])
  const cents = Math.round(Number(price) * 100)
  const shares = Number(quantity)
  const valid = /^[A-Z][A-Z0-9.-]{0,9}$/.test(symbol) &&
    /^\d+(\.\d{1,2})?$/.test(price) && cents > 0 &&
    /^\d+$/.test(quantity) && shares > 0 && Number.isSafeInteger(cents * shares)

  return (
    <>
      <header><div className="bar">
        <img src="/favicon.svg" alt="" width="34" />
        <strong>MarketMaker</strong>
        <span className="mode">Local simulation</span>
      </div></header>
      <main>
        <div className="workspace">
          <form className={side.toLowerCase()} onSubmit={event => {
            event.preventDefault()
            if (valid) setOrders([...orders, { side, symbol, cents, shares }])
          }}>
            <div className="heading"><h1>Order ticket</h1><small>Limit order</small></div>
            <div className="switch">
              {(['Buy', 'Sell'] as const).map(action =>
                <button type="button" key={action} aria-pressed={action === side}
                  onClick={() => setSide(action)}>{action}</button>)}
            </div>
            <label>Symbol
              <span className="field">
                <input value={symbol} onChange={e => setSymbol(e.target.value.toUpperCase())}
                  maxLength={10} placeholder="Ticker" pattern="[A-Z][A-Z0-9.\-]{0,9}" required />
              </span>
            </label>
            <label>Limit price
              <span className="field">
                <input inputMode="decimal" value={price} onChange={e => setPrice(e.target.value)}
                  placeholder="0.00" required />
                USD
              </span>
            </label>
            <label>Quantity
              <span className="field">
                <input inputMode="numeric" value={quantity} onChange={e => setQuantity(e.target.value)}
                  placeholder="0" required />
                Shares
              </span>
            </label>
            <div className="total">Order value <output>{valid ? money(cents * shares) : '—'}</output></div>
            {!valid && <p role="alert">Enter a ticker, a positive price with up to two decimal places and a whole number of shares.</p>}
            <button className="submit" disabled={!valid}>{side} {symbol} <span aria-hidden="true">→</span></button>
          </form>
          <section className="chart" aria-label="Chart placeholder">
            <div className="heading"><h2>{symbol || '—'} <span>/ USD</span></h2><small>Price chart</small></div>
            <div className="grid">
              <svg width="46" height="46" viewBox="0 0 48 48" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
                <path d="M11 19v6m0 12v6M24 5v6m0 17v7M37 10v7m0 15v6"/>
                <path d="M7 25h8v12H7zM20 11h8v17h-8zM33 17h8v15h-8z"/>
              </svg>
              <span>Awaiting market data</span>
            </div>
          </section>
        </div>
        <section className="orders">
          <div className="heading"><h2>Session orders</h2><small>Cleared on refresh</small></div>
          <div aria-live="polite">
            {!orders.length && <p>No simulated orders yet</p>}
            {orders.map((order, i) => <div className="row" key={i}>
              <b className={order.side.toLowerCase()}>{order.side}</b>
              <strong>{order.symbol}</strong>
              <span>{order.shares} × {money(order.cents)}</span>
              <span>{money(order.cents * order.shares)}</span>
              <button onClick={() => setOrders(orders.filter((_, j) => j !== i))}>Cancel</button>
            </div>)}
          </div>
        </section>
      </main>
    </>
  )
}

export default App
