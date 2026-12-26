# spacedub

A machine that plays dub continuously, inspired by Zion's dub in
*Neuromancer*. It synthesizes a full reggae band and dubs it live through a
simulated mixing desk.

Built so far: a mixing desk with tape echo, spring and chamber; a
seven-voice synthesized band; a conductor that dubs it; and a generator
and clock that decide what is playing from the time alone. Most of it has
not been listened to yet: see STATE.md.

```
scripts/build-dsp.sh               # compile and install the Faust spring
scripts/install-services.sh        # install and start the three user services
systemctl --user status spacedub-engine spacedub-stream spacedub-panel
journalctl --user -u spacedub-engine -f
```

The panel is at `http://<tailscale address>:8460/`.

- [`spec.md`](spec.md): what gets built
- [`brief.md`](brief.md): why
- [`STATE.md`](STATE.md): where things stand
- [`AGENTS.md`](AGENTS.md): how agents work in this repo
