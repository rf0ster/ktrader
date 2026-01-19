# Kalshi Trader

A Rust REST API server that wraps the Kalshi prediction market API, providing a clean web layer over a reusable client library.

## Project Structure

```
src/
├── main.rs                              # Router setup and server startup only
├── state.rs                             # AppState shared across handlers
├── handlers/                            # Web layer (HTTP concerns)
│   ├── mod.rs                          # Handler exports
│   ├── exchange.rs                     # GET /exchange/status handler
│   ├── portfolio.rs                    # GET /portfolio/balance handler
│   ├── market.rs                       # GET /markets handler + MarketsQuery
│   ├── events.rs                       # GET /events handler + EventsQuery
│   └── series.rs                       # GET /series handler + SeriesQuery
└── kalshi/                             # Reusable Kalshi API client library
    ├── mod.rs                          # Module exports and re-exports
    ├── client.rs                       # KalshiClient - main API client
    ├── auth.rs                         # RSA-PSS authentication helpers
    ├── error.rs                        # Error types using thiserror
    └── resources/
        ├── mod.rs                      # Resource module exports
        ├── exchange/
        │   ├── mod.rs                  # ExchangeResource handler
        │   └── types.rs                # ExchangeStatus type
        ├── portfolio/
        │   ├── mod.rs                  # PortfolioResource handler
        │   └── types.rs                # PortfolioBalance type
        ├── market/
        │   ├── mod.rs                  # MarketResource handler
        │   └── types.rs                # Market types, enums, GetMarketsParams
        ├── events/
        │   ├── mod.rs                  # EventsResource handler
        │   └── types.rs                # Event, Milestone, GetEventsParams
        └── series/
            ├── mod.rs                  # SeriesResource handler
            └── types.rs                # Series, FeeType, GetSeriesParams
```

## Architecture

- **`main.rs`** - Only routing and server startup. No handler logic or types.
- **`state.rs`** - Contains `AppState` with `Arc<KalshiClient>` for shared access.
- **`handlers/`** - Web layer with HTTP-specific concerns (query params, status codes, JSON responses).
- **`kalshi/`** - Standalone client library, reusable without the web framework.

## Building and Running

```bash
cargo build           # Build the project
cargo run             # Run the server (starts on port 3000)
cargo test            # Run tests
```

## API Endpoints

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/` | None | Welcome message |
| GET | `/exchange/status` | None | Get Kalshi exchange status |
| GET | `/portfolio/balance` | RSA-PSS | Get portfolio balance (authenticated) |
| GET | `/markets` | None | List markets with filters |
| GET | `/events` | None | List events with filters |
| GET | `/series` | None | List series with filters |

### Query Parameters

**GET /markets**
- `limit`, `cursor`, `event_ticker`, `series_ticker`, `status`, `tickers`
- `min_close_ts`, `max_close_ts`, `min_open_ts`, `max_open_ts`
- `exclude_ts_filter`, `mve_filter`

**GET /events**
- `limit`, `cursor`, `status`, `series_ticker`
- `with_nested_markets`, `with_milestones`, `min_close_ts`

**GET /series**
- `category`, `tags`, `include_product_metadata`, `include_volume`

## Configuration

The application expects these files in the project root:
- `kalshi_api_key.txt` - Your Kalshi API key ID
- `kalshi_private_rsa.key` - RSA private key in PKCS#1 PEM format

## Authentication

Kalshi uses RSA-PSS authentication for private endpoints:
1. Message format: `{timestamp}{http_method}{path}`
2. Sign with RSA-PSS + SHA256
3. Three headers required:
   - `KALSHI-ACCESS-KEY` - API key ID
   - `KALSHI-ACCESS-TIMESTAMP` - Unix timestamp (milliseconds)
   - `KALSHI-ACCESS-SIGNATURE` - Base64-encoded signature

## Key Types

### Market Types
- `MarketStatus`: Unopened, Open, Paused, Closed, Settled
- `MarketType`: Binary, Scalar
- `MarketResult`: Yes, No, None
- `StrikeType`: Greater, GreaterOrEqual, Less, LessOrEqual, Between, Functional, Custom, Structured

### Event Types
- `EventStatus`: Open, Closed, Settled

### Series Types
- `FeeType`: Quadratic, QuadraticWithMakerFees, Flat

## Key Dependencies

| Dependency | Purpose |
|------------|---------|
| **axum** 0.8 | Web framework with JSON features |
| **tokio** 1 | Async runtime (full features) |
| **reqwest** 0.12 | HTTP client (rustls-tls) |
| **serde** 1 | JSON serialization |
| **thiserror** 2 | Error type derivation |
| **rsa** 0.9 | RSA cryptography |
| **sha2** 0.10 | SHA256 hashing |
| **base64** 0.22 | Base64 encoding |

## Design Patterns

### Resource Pattern
Each API resource is accessed via a borrowed handle:
```rust
client.portfolio()  // → PortfolioResource<'a>
client.exchange()   // → ExchangeResource<'a>
client.market()     // → MarketResource<'a>
client.events()     // → EventsResource<'a>
client.series()     // → SeriesResource<'a>
```

### Builder Pattern
Query parameters use method chaining:
```rust
GetMarketsParams::new()
    .limit(50)
    .status(MarketStatus::Open)
    .event_ticker("PRES-2024")
```

### Error Handling
All errors use `thiserror`:
```rust
pub enum KalshiError {
    RequestError(reqwest::Error),
    ApiError { status: u16, message: String },
    IoError(std::io::Error),
    RsaError(String),
}
```

## API URLs

- **Production**: `https://api.elections.kalshi.com/trade-api/v2`
- **Demo**: `https://demo-api.kalshi.co/trade-api/v2`

Select via `KalshiClient::new()` (production) or `KalshiClient::new_demo()`.
