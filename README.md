# spacedub

A machine that plays dub continuously, inspired by Zion's dub in
*Neuromancer*. It synthesizes a full reggae band and dubs it live through a
simulated mixing desk.

Built so far: a mixing desk with tape echo, spring and chamber; a
synthesized band; a conductor that dubs it, with builds, drops and a story
to each track; a generator and clock that decide what is playing from the
time alone; 58 presets from roots dub to house, techno and jungle; and
three things from outside: a lean from the day's numbers, phone recordings
that turn up in the echo, and the day's headlines through a vocoder. Most
of it has not been listened to yet: see STATE.md.

There are two engines that play the same music: SuperCollider on the
desktop (`engine/`, `panel/`), and the whole machine again as a web page
(`web/`, at https://spacedub.elialbert.com; see `web/README.md`).

```
scripts/build-dsp.sh               # compile and install the Faust spring
scripts/install-services.sh        # install and start the three user services
scripts/serve-https.sh             # HTTPS on the tailnet, for the microphone
systemctl --user status spacedub-engine spacedub-stream spacedub-panel
journalctl --user -u spacedub-engine -f
```

The panel is at `https://<machine name>:8448/` (HTTPS, needed for the
record button) and at `http://<tailscale address>:8460/`.

- [`spec.md`](spec.md): what gets built
- [`brief.md`](brief.md): why
- [`STATE.md`](STATE.md): where things stand
- [`AGENTS.md`](AGENTS.md): how agents work in this repo
- [`docs/LISTENING.md`](docs/LISTENING.md): what has been heard, and what
  to ask
- [`docs/`](docs/): the plans each batch was built from, and the reviews
