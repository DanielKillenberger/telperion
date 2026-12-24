# Friction

- **23 December 2026: the gate's own tests take 3.5 minutes.** `scripts/gate.test.mjs` starts the gate about 90 times, and each start runs Node several times to read keys. Every change to the gate cost that wait. One Node call that returns all keys would remove most of it.
- **23 December 2026: the desktop was overloaded.** The first timing run was stopped after 279 tests at the owner's request, and the work waited for some hours. The queue counts memory and the card, not processor load.
