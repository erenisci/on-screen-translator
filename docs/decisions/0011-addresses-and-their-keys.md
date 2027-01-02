---
summary: "Which server addresses are allowed (http only for this computer and private number addresses), why a refused one is never replaced, and why a key belongs to one address."
status: accepted
date: 2027-01-02
---

# ADR 0011: Addresses of one's own, and the keys that belong to them

## Status

Accepted, 2027-01-02. Changes the rule "plain HTTP only to this computer" in [security.md](../security.md).

## Context

Two services have an address the person types: LibreTranslate and the OpenAI-compatible model. The usual server at home, `http://192.168.1.10:5000`, has no certificate and must be usable. An address that cannot be used must be named to the person, and a key must reach nobody but the server it was entered for.

## Decision

1. **Allowed**: `https://` to any host. `http://` only to this computer (`localhost`, `127.0.0.0/8`, `[::1]`) and to private number addresses (`10.…`, `172.16.…` to `172.31.…`, `192.168.…`, IPv6 `fc00::/7`).
2. **Refused**: `http://` to anything else, also to names such as `http://nas`; an address with a user name or password in it; anything that is no web address.
3. **A refused address is kept as typed and never replaced.** Translating ends with `PROVIDER_ADDRESS`, which says what to type, and nothing is sent. Only an empty field means the public LibreTranslate server.
4. **A key belongs to scheme, host and port.** They are stored with it in Credential Manager. For another address it is not sent. The request still goes out, because many servers need no key; if the server asks for one, the message says that the saved key belongs elsewhere.
5. **Keys from 1.0.2 and older** name no address. At the first start they are bound to the one that is set then. If there is no usable one, or the settings cannot be read, that is noted instead, and the key has to be entered again: a later start must not give it to another address.
6. **No redirects**, and **no proxy** for the addresses that may use plain HTTP: both would carry text or key to somebody else.

Code: `translate/address.rs` (the rule), `translate::build_provider` (the only place where a stored key becomes a sent one), `secrets.rs`.

## Alternatives

- **Only HTTPS and this computer, with a message.** Safer, but it makes LibreTranslate at home unusable for most people: a certificate for a private address is work for experts. The text would then go to a public service instead, which is worse.
- **Names as well** (`http://nas`, `.local`). The network the laptop is in today decides where a name leads. In a café that is somebody else. The number is shown by every router, and HTTPS works with names.
- **Refuse to save a bad address.** Then the old one stays in force, and that is often the empty field, the public server. It would also block all other settings, because they are saved together.
- **One key per address, several kept.** More to show and to delete, for a case that is rare.

## Consequences

- On the home network, text and key travel readable over plain HTTP. Whoever shares that network can read them. Settings should say so beside the field.
- A private number address exists in every network. Away from home, `192.168.1.10` may be somebody else's computer, and it would receive the text. Accepted: the person chose the address, and HTTPS removes the risk.
- Changing `http` to `https`, or the port, asks for the key again.
- 1.0.2 can still read the keys and the settings after going back.
