# Kalshi Trader

A Rust REST API server that wraps the Kalshi prediction market API, providing a clean web layer over a reusable client library.

## Project Structure

```
src/
├── main.rs                              # Router setup, config/logger init, server startup
├── config.rs                            # Global configuration from config.json
├── state.rs                             # AppState shared across handlers
├── handlers/                            # Web layer (HTTP concerns)
│   ├── mod.rs                          # Handler exports
│   ├── exchange.rs                     # GET /exchange/status handler
│   ├── portfolio.rs                    # GET /portfolio/balance handler
│   ├── market.rs                       # GET /markets handler + MarketsQuery
│   ├── events.rs                       # GET /events handler + EventsQuery
│   ├── series.rs                       # GET /series handler + SeriesQuery
│   └── filters.rs                      # GET /filters/nba_games handler
├── filters/                            # Custom filtering layer over base API
│   ├── mod.rs                          # Filter module exports
│   └── nba_games.rs                    # NBA games filter (KXNBAGAME series)
├── workflows/                          # Background business logic processes
│   ├── mod.rs                          # Workflow exports
│   └── high_confidence_nba.rs          # High confidence NBA game monitor
├── logger/                             # Custom trait-based logging system
│   ├── mod.rs                          # Logger exports and re-exports
│   ├── init.rs                         # Logger initialization from env vars
│   ├── config.rs                       # LogConfig - log level configuration
│   ├── level.rs                        # LogLevel enum definitions
│   ├── traits.rs                       # Logger trait abstraction
│   ├── console.rs                      # ConsoleLogger implementation
│   ├── file.rs                         # FileLogger implementation
│   └── filtered.rs                     # FilteredLogger wrapper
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

- **`main.rs`** - Router setup, config loading, logger initialization, workflow spawning, and server startup.
- **`config.rs`** - Global configuration loaded from `config.json`, accessible via `config()` function.
- **`state.rs`** - Contains `AppState` with `Arc<KalshiClient>` for shared access.
- **`handlers/`** - Web layer with HTTP-specific concerns (query params, status codes, JSON responses).
- **`filters/`** - Custom filtering logic over base Kalshi API (e.g., NBA games filter).
- **`workflows/`** - Background tasks that run business logic in separate tokio tasks.
- **`logger/`** - Trait-based logging abstraction with console and file implementations.
- **`kalshi/`** - Standalone client library, reusable without the web framework.

## Building and Running

```bash
cargo build           # Build the project
cargo run             # Run the server (starts on port 3000)
cargo test            # Run tests
```

## Environment Variables

| Variable | Values | Default | Description |
|----------|--------|---------|-------------|
| `KTRADE_LOG` | `console`, `file` | `file` | Log output target |
| `KTRADE_LOG_LVL` | `DEBUG`, `DIAG`, `DEBUG\|DIAG` | (none) | Additional log levels to enable |

## API Endpoints

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/` | None | Welcome message |
| GET | `/exchange/status` | None | Get Kalshi exchange status |
| GET | `/portfolio/balance` | RSA-PSS | Get portfolio balance (authenticated) |
| GET | `/markets` | None | List markets with filters |
| GET | `/events` | None | List events with filters |
| GET | `/series` | None | List series with filters |
| GET | `/filters/nba_games` | None | Get NBA game markets (filtered view) |

### Query Parameters

**GET /markets**
- `limit`, `cursor` - Pagination
- `event_ticker`, `series_ticker`, `status`, `tickers` - Filters
- `min_created_ts`, `max_created_ts` - Creation time range
- `min_close_ts`, `max_close_ts` - Close time range
- `min_settled_ts`, `max_settled_ts` - Settlement time range
- `mve_filter` - Multivariate event filter (`only` or `exclude`)

**GET /events**
- `limit`, `cursor` - Pagination
- `status`, `series_ticker` - Filters
- `with_nested_markets`, `with_milestones` - Include options
- `min_close_ts` - Minimum close timestamp

**GET /series**
- `category`, `tags` - Filters
- `include_product_metadata`, `include_volume` - Include options

**GET /filters/nba_games**
- `min_yes_ask_dollars` - Minimum YES ask price filter
- `active_only` - Only show active markets

## Configuration

### Required Files

The application expects these files in the project root:
- `config.json` - Application configuration (polling frequency, thresholds)
- `kalshi_api_key.txt` - Your Kalshi API key ID
- `kalshi_private_rsa.key` - RSA private key in PKCS#1 PEM format

### config.json

```json
{
  "polling_frequency_secs": 30,
  "min_yes_ask_dollars": 0.97
}
```

| Field | Type | Description |
|-------|------|-------------|
| `polling_frequency_secs` | u64 | How often workflows poll for data (seconds) |
| `min_yes_ask_dollars` | f64 | Minimum yes ask price for high-confidence detection |

### Accessing Config in Code

```rust
use crate::config::config;

let cfg = config();
println!("Polling every {} seconds", cfg.polling_frequency_secs);
println!("Min threshold: ${}", cfg.min_yes_ask_dollars);
```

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
- `MarketLifecycleStatus`: Initialized, Inactive, Active, Closed, Determined, Disputed, Amended, Finalized
- `MarketType`: Binary, Scalar
- `MarketResult`: Yes, No, None
- `StrikeType`: Greater, GreaterOrEqual, Less, LessOrEqual, Between, Functional, Custom, Structured
- `MveFilter`: Only, Exclude

### Event Types
- `EventStatus`: Open, Closed, Settled

### Series Types
- `FeeType`: Quadratic, QuadraticWithMakerFees, Flat

### Log Levels
- `LogLevel`: Debug, Diag, Info, Warn, Error, Fatal

## Key Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| **axum** | 0.8 | Web framework with JSON features |
| **tokio** | 1 | Async runtime (full features) |
| **reqwest** | 0.12 | HTTP client (rustls-tls) |
| **serde** | 1 | JSON serialization |
| **serde_json** | 1 | JSON parsing |
| **thiserror** | 2 | Error type derivation |
| **rsa** | 0.9 | RSA cryptography |
| **sha2** | 0.10 | SHA256 hashing |
| **base64** | 0.22 | Base64 encoding |
| **rand** | 0.8 | Random number generation for RSA-PSS |
| **chrono** | 0.4 | Date/time for logging timestamps |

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

### Logger Trait
Swappable logging implementations:
```rust
pub trait Logger: Send + Sync {
    fn debug(&self, msg: &str);
    fn diag(&self, msg: &str);
    fn info(&self, msg: &str);
    fn warn(&self, msg: &str);
    fn error(&self, msg: &str);
    fn fatal(&self, msg: &str);
}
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

## Logging

The logger system supports multiple output targets and configurable log levels:

```rust
// Initialize from environment variables
let log = init_logger();

// Always enabled
log.info("Server starting");
log.warn("Connection slow");
log.error("Request failed");
log.fatal("Critical failure");

// Only if KTRADE_LOG_LVL includes DEBUG
log.debug("Detailed debug info");

// Only if KTRADE_LOG_LVL includes DIAG
log.diag("Diagnostic info");
```

Output formats:
- **Console**: `[INFO] 2024-01-15 10:30:00 | Server starting`
- **File**: Same format, written to `./ktrader.log`

## Workflows

Workflows are background processes that run business logic in separate tokio tasks. They are spawned at application startup and run independently of the HTTP server.

### High Confidence NBA Workflow

Monitors NBA game markets for high-confidence opportunities.

**Configuration (from config.json):**
- `polling_frequency_secs` - How often to poll for new markets
- `min_yes_ask_dollars` - Minimum yes ask price threshold
- Filter: Active markets only (hardcoded)

**Behavior:**
- Continuously polls the NBA games filter for active markets meeting the price threshold
- Logs newly discovered markets with ticker, price, status, and title
- Tracks seen markets to avoid duplicate notifications

**Log output example:**
```
[INFO] HIGH CONFIDENCE NBA GAME FOUND | ticker: KXNBAGAME-24-ABC | yes_ask: $0.98 | status: Active | title: Lakers vs Celtics
```

### Creating New Workflows

1. Create a new file in `src/workflows/`
2. Implement an async function that accepts `Arc<KalshiClient>` and `Arc<dyn Logger>`
3. Export the function from `src/workflows/mod.rs`
4. Spawn the workflow in `main.rs` using `tokio::spawn()`

```rust
use crate::config::config;

pub async fn run_my_workflow(
    client: Arc<KalshiClient>,
    logger: Arc<dyn Logger>,
) {
    let cfg = config();
    loop {
        // Business logic here
        tokio::time::sleep(Duration::from_secs(cfg.polling_frequency_secs)).await;
    }
}
```

## API URLs

- **Production**: `https://api.elections.kalshi.com/trade-api/v2`
- **Demo**: `https://demo-api.kalshi.co/trade-api/v2`

Select via `KalshiClient::new()` (production) or `KalshiClient::new_demo()`.
