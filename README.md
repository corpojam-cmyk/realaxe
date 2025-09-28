# Axum and Surrealdb CRUD RESTful api draft.

```
█▀███  ▓█████ ▄▄▄       ██▓    ▄▄▄      ▒██   ██▒▓█████
▓██ ▒ ██▒▓█   ▀▒████▄    ▓██▒   ▒████▄    ▒▒ █ █ ▒░▓█   ▀
▓██ ░▄█ ▒▒███  ▒██  ▀█▄  ▒██░   ▒██  ▀█▄  ░░  █   ░▒███
▒██▀▀█▄  ▒▓█  ▄░██▄▄▄▄██ ▒██░   ░██▄▄▄▄██  ░ █ █ ▒ ▒▓█  ▄
░██▓ ▒██▒░▒████▒▓█   ▓██▒░██████▒▓█   ▓██▒▒██▒ ▒██▒░▒████▒
░ ▒▓ ░▒▓░░░ ▒░ ░▒▒   ▓▒█░░ ▒░▓  ░▒▒   ▓▒█░▒▒ ░ ░▓ ░░░ ▒░ ░
  ░▒ ░ ▒░ ░ ░  ░ ▒   ▒▒ ░░ ░ ▒  ░ ▒   ▒▒ ░░░   ░▒ ░ ░ ░  ░
  ░░   ░    ░    ░   ▒     ░ ░    ░   ▒    ░    ░     ░
   ░        ░  ░     ░  ░    ░  ░     ░  ░ ░    ░     ░  ░

                                                          ```

Basic CRUD for model
```rs
Item
```

<inspired by `gerust` template>

## Prerequisites

* Rust (install via [rustup](https://rustup.rs))

## Project Structure

```
.
├── config      > `Config` struct built from env and TOML
├── controllers >  logic
├── db          >  database access & entity definition
├── middlewares >  auth and alikes
├── errors.rs   >  app errors
├── lib.rs      >  init and run app
├── main.rs     >  entry point
├── routes.rs   >  url to handler mappings
└── state.rs    >  shared states like db connections etc


```

### Environment

The project uses `.env` and `.env.test` files to store configuration settings for the development and test environments respectively. Those files are read automatically by the parts of the application that require configuration settings to be present.
