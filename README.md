# WA Kitchen Engine

A WhatsApp ordering bot for restaurants, written in Rust with Actix Web and
Meta's WhatsApp Cloud API.

Customers message the restaurant on WhatsApp, and the bot replies with the menu.
Right now it can show the menu and confirm the dish a customer picks. Orders and
payments are not built yet, and the menu is sample data.

## Setup

You need:

- A recent stable version of [Rust](https://rustup.rs)
- A [Meta app](https://developers.facebook.com/apps) with WhatsApp added

Create a `.env` file in the project root:

```env
PORT=8080
WA_TOKEN=
WA_PHONE_ID=
WA_VERIFY_TOKEN=
WA_APP_SECRET=
```

| Variable | What it is |
|---|---|
| `PORT` | Port the server runs on |
| `WA_TOKEN` | WhatsApp Cloud API access token |
| `WA_PHONE_ID` | ID of the phone number that sends messages (not the number itself) |
| `WA_VERIFY_TOKEN` | Any secret text you choose, also entered in the Meta dashboard |
| `WA_APP_SECRET` | Your Meta app's secret, used to check that webhooks come from Meta |

All of them are required. The server won't start if one is missing.

## Run

```sh
cargo run
```

The server runs on `http://127.0.0.1:<PORT>`.

## Connect to WhatsApp

Meta needs a public HTTPS address to reach your server. For local development,
use a tunnel such as [ngrok](https://ngrok.com):

```sh
ngrok http 8080
```

Then, in your Meta app's WhatsApp webhook settings:

1. Set the callback URL to `https://<your-public-address>/api/webhook`.
2. Set the verify token to your `WA_VERIFY_TOKEN`.
3. Subscribe to the `messages` field.

Send "menu" to your WhatsApp number to try it.

## Test

```sh
cargo test
```

## Project structure

```
src/
  api/routes/     Webhook endpoints
  config/         Settings from the environment
  services/
    bot/          Reads incoming messages and decides what to reply
    menu/         Dishes and prices
    messaging/    Sends messages through the WhatsApp Cloud API
```
