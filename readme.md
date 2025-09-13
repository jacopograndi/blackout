# Blackout

![Screenshot](./wasm/screenshot.png)

Simple implementation of the blackout (or [lights out](https://en.wikipedia.org/wiki/Lights_Out_(game))) game.
This is the first step for my study of miniquad, which is a very low dependency graphics library.
The journey will hopefully culminate in porting and resuming development of voxel-experiment.
I grew tired of having to rely on 400+ dependencies.

## Engine and renderer

The engine relies on miniquad's event loop and is very basic.
This renderer only draws colored axis aligned quads. 
It is easily extendable in order to draw images and image sections.

## Solver

The game is solved via gaussian elimination, which is much faster than search.
Thanks to [Keith Schwarz](https://keithschwarz.com/interesting/code/?dir=lights-out) for sharing the algorithm.
I added the last bruteforce step to find the optimal solution from the ones provided by gaussian elimination.
I checked up to 5x5 boards that every solution found is optimal (see src/analysis.rs).
