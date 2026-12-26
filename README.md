# spacedub

A machine that plays dub continuously, inspired by Zion's dub in
*Neuromancer*. It synthesizes a full reggae band and dubs it live through a
simulated mixing desk.

Milestone 0 (plumbing) is done: a silent engine with its safety bus, a
phone panel and an MP3 stream, all private to the tailnet, calibrated to the
sub. No music yet. Milestone 1, the desk and effects, is next.

```
scripts/install-services.sh        # install and start the three user services
systemctl --user status spacedub-engine spacedub-stream spacedub-panel
journalctl --user -u spacedub-engine -f
```

The panel is at `http://<tailscale address>:8460/`.

- [`spec.md`](spec.md): what gets built
- [`brief.md`](brief.md): why
- [`STATE.md`](STATE.md): where things stand
- [`AGENTS.md`](AGENTS.md): how agents work in this repo
