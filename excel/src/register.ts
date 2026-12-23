import { load } from "../../wasm/js/arch-geom.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  WINDER_TREAD: functions.winderTread,
  FLIGHT_CLEAR_HEIGHT: functions.flightClearHeight,
  WINDER_CLEAR_HEIGHT: functions.winderClearHeight,
  HEADROOM_OPENING_START: functions.headroomOpeningStart,
  STAIR_LANDINGS: functions.stairLandings,
  RAFTER_CUTS: functions.rafterCuts,
  HIP_ROOF_FRAMING: functions.hipRoofFraming,
  OVERHANG_FINS_SHADE: functions.overhangFinsShade,
  WINDOW_GRID_SHADE: functions.windowGridShade,

  PITCH_ANGLE: functions.pitchAngle,
  PITCH_FROM_ANGLE: functions.pitchFromAngle,
  SLOPE_FACTOR: functions.slopeFactor,
  RAFTER_LENGTH: functions.rafterLength,
  ARC_FROM_CHORD_RISE: functions.arcFromChordRise,
  ARC_FROM_RADIUS_ANGLE: functions.arcFromRadiusAngle,
  POLYGON_PROPS: functions.polygonProps,
  POLYGON_VOLUME_UNDER_PLANE: functions.polygonVolumeUnderPlane,
  CURVED_RAMP_SLOPES: functions.curvedRampSlopes,
  RESULTANT_SLOPE: functions.resultantSlope,
  RAMP_LAYOUT: functions.rampLayout,
  RAMP_CHECK: functions.rampCheck,
  HIP_VALLEY: functions.hipValley,
  HIP_VALLEY_AT_CORNER: functions.hipValleyAtCorner,
  ROOF_SURFACE_AREA: functions.roofSurfaceArea,
  GABLE_END_AREA: functions.gableEndArea,
  SHADOW_ANGLES: functions.shadowAngles,
  OVERHANG_SHADE: functions.overhangShade,
  OVERHANG_PROJECTION: functions.overhangProjection,
  FIN_SHADE: functions.finShade,
  STAIR_LAYOUT: functions.stairLayout,
  SPIRAL_STAIR_LAYOUT: functions.spiralStairLayout,
  PRISMOIDAL_VOLUME: functions.prismoidalVolume,
  AVERAGE_END_AREA_VOLUME: functions.averageEndAreaVolume,
  FRUSTUM_VOLUME: functions.frustumVolume,
  CONE_FRUSTUM_VOLUME: functions.coneFrustumVolume,
  SPHERICAL_CAP_VOLUME: functions.sphericalCapVolume,
  STAIR_CHECK: functions.stairCheck,
  POLYGON_WITH_HOLES_PROPS: functions.polygonWithHolesProps,
  POLYGON_CLIP_HALF_PLANE: functions.polygonClipHalfPlane,
  POLYGON_CLIP_CONVEX: functions.polygonClipConvex,
  POLYGON_OFFSET: functions.polygonOffset,
  POLYGON_TRIANGULATE: functions.polygonTriangulate,
  FINITE_OVERHANG_SHADE: functions.finiteOverhangShade,
  GRID_VOLUME: functions.gridVolume,
  TRUNCATED_PRISM_VOLUME: functions.truncatedPrismVolume,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_arch_geom_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
