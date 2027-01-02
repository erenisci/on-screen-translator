---
summary: "Why Esc closes the panel together with the overlay, and why Keep open is one setting that the next result respects."
status: accepted
date: 2027-01-02
---

# ADR 0012: Esc ends the panel too, and Keep open keeps it

## Status

Accepted, 2027-01-02. Before that overlay and panel closed independently of each other.

## Context

Up to 1.0.2 `Esc` closed only the overlay. The panel stayed in front of everything until somebody clicked its cross, after every single capture. Somebody who wanted one word had to clean up by hand, and a forgotten panel was photographed and read in the next capture. But some people do want it to stay: they compare several texts, or copy from it into another window.

## Decision

1. `Esc` and a right click end the capture as a whole: overlay, picture, panel, stored result.
2. *Keep open* in the panel (`keepPanel`, off by default) lets it outlive its capture. It is a setting and not a state of one window, because whoever wants it wants it the next time as well.
3. A kept panel takes the next result where it stands and in the size it has.
4. `Esc` pressed in the panel itself closes it, kept or not.
5. A panel that is not kept is hidden before the next picture is taken.

## Alternatives

- **The panel always stays**, as before. One more click after each capture, for everybody, for the sake of a few.
- **The panel always goes.** Then nothing can be compared or copied at leisure.
- **First `Esc` the panel, second `Esc` the overlay.** The person has to think about which window is in front.

## Consequences

- Whoever was used to the panel staying has to press *Keep open* once.
- A kept panel is in the next picture of the screen, where the person left it.
- The text of a kept panel stays in memory until the panel is closed.
