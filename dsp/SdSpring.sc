// SuperCollider class for the Faust spring in SdSpring.dsp. Written by hand
// (faust2supercollider needs Ruby to write it). The control order must
// match the [0] [1] [2] order in the .dsp file.
SdSpring : MultiOutUGen {
	*ar { |in, decay = 2.5, bright = 0.3, wobble = 0.5|
		^this.multiNew('audio', in, decay, bright, wobble)
	}
	init { |... theInputs|
		inputs = theInputs;
		^this.initOutputs(2, rate)
	}
	checkInputs {
		if(inputs[0].rate != 'audio') { ^"input is not audio rate" };
		^this.checkValidInputs
	}
	name { ^"SdSpring" }
}
