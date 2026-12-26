//! The whole machine in one piece: the controller and the sound engine on
//! one thread, with a clock that is the audio itself. This is what the CLI
//! renders with and what the tests measure. The browser runs the same two
//! halves on two threads.

use crate::controller::{Config, Controller};
use crate::dsp::engine::Engine;
use crate::dsp::ugens::SUB;

/// The controller looks at the clock this often, in control blocks: about
/// 30 ms at 48 kHz, as the SuperCollider sequencer's tick was.
const TICK_BLOCKS: usize = 22;

pub struct Machine {
    pub c: Controller,
    pub e: Engine,
    /// The wall clock (Unix seconds) at frame 0.
    pub unix0: f64,
    blocks: usize,
    /// Messages for the page are kept only if this is set.
    pub keep_msgs: bool,
}

impl Machine {
    pub fn new(cfg: Config, unix0: f64) -> Machine {
        let sr = cfg.sr;
        let seed = cfg.seed;
        let c = Controller::new(cfg);
        let e = Engine::new(sr as f32, seed ^ 0x5DEECE66D);
        let mut m = Machine { c, e, unix0, blocks: 0, keep_msgs: false };
        m.c.begin(0.0, unix0, 0.0);
        m.pump();
        m
    }
    pub fn sr(&self) -> f64 {
        self.c.sr
    }
    /// Seconds of audio made so far.
    pub fn now(&self) -> f64 {
        self.e.frame as f64 / self.c.sr
    }
    /// Hand the controller's events to the engine.
    pub fn pump(&mut self) {
        for ev in self.c.take_events() {
            self.e.push(ev);
        }
        if !self.keep_msgs {
            self.c.msgs.clear();
        }
    }
    pub fn tick(&mut self) {
        let t = self.now();
        self.c.tick(self.e.frame as f64, self.unix0 + t, t);
        self.pump();
    }
    /// A command, as the page would send it (tab-separated).
    pub fn cmd(&mut self, line: &str) {
        self.c.command(line);
        self.pump();
    }
    pub fn p(&mut self, key: &str, v: f64) {
        self.c.p(key, v);
        self.pump();
    }
    /// One control block of sound.
    pub fn block(&mut self, l: &mut [f32; SUB], r: &mut [f32; SUB]) {
        if self.blocks % TICK_BLOCKS == 0 {
            self.tick();
        }
        self.blocks += 1;
        self.e.process(l, r);
    }
    /// Run for a while, handing each block to `sink`.
    pub fn run(&mut self, seconds: f64, mut sink: impl FnMut(&[f32; SUB], &[f32; SUB])) {
        let n = (seconds * self.c.sr / SUB as f64).round() as usize;
        let mut l = [0.0f32; SUB];
        let mut r = [0.0f32; SUB];
        for _ in 0..n {
            self.block(&mut l, &mut r);
            sink(&l, &r);
        }
    }
    /// Run for a while and keep what came out: (left, right).
    pub fn capture(&mut self, seconds: f64) -> (Vec<f32>, Vec<f32>) {
        let mut a = Vec::new();
        let mut b = Vec::new();
        self.run(seconds, |l, r| {
            a.extend_from_slice(l);
            b.extend_from_slice(r);
        });
        (a, b)
    }
    pub fn skip(&mut self, seconds: f64) {
        self.run(seconds, |_, _| {});
    }
}
