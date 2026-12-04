import { call, engine } from "./engine.ts";

/**
 * The angle of a slope from its rise and run.
 * @customfunction PITCH_ANGLE
 * @param rise The rise, not negative, in the unit of the run.
 * @param run The horizontal run, greater than 0, in the unit of the rise.
 * @returns The angle in radians, in [0, pi/2).
 */
export function pitchAngle(rise: number, run: number): number {
  return call(() => engine().f64.pitchAngle(rise, run));
}

/**
 * The pitch (rise / run) of a slope at an angle.
 * @customfunction PITCH_FROM_ANGLE
 * @param angle The slope angle in radians, in [0, pi/2).
 * @returns The pitch, a ratio without unit.
 */
export function pitchFromAngle(angle: number): number {
  return call(() => engine().f64.pitchFromAngle(angle));
}

/**
 * The slope factor sqrt(1 + pitch^2): the length along the slope per unit of run.
 * @customfunction SLOPE_FACTOR
 * @param pitch The pitch (rise / run), not negative, a ratio without unit.
 * @returns The slope factor, a ratio without unit.
 */
export function slopeFactor(pitch: number): number {
  return call(() => engine().f64.slopeFactor(pitch));
}

/**
 * The length of a common rafter over a horizontal run.
 * @customfunction RAFTER_LENGTH
 * @param run The horizontal run, greater than 0, in a length unit.
 * @param pitch The pitch (rise / run), not negative, a ratio without unit.
 * @returns The rafter length, in the unit of the run.
 */
export function rafterLength(run: number, pitch: number): number {
  return call(() => engine().f64.rafterLength(run, pitch));
}
