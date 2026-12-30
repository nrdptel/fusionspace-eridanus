// Reads ghost files back with readers this project didn't write, and holds each format to the
// others (M7.2g, ADR-313):
//
// - JSON: Ajv, against schema/cli/ghost.schema.json.
// - CZML: CesiumJS's own CzmlDataSource. Each position it interpolates, at every moment, is taken
//   into the pad's frame by Cesium's Transforms and held to the JSON's east, north and up; the
//   file holds no sample more.
// - glTF: Khronos's glTF-Validator (no error), then glTF-Transform's reader. Each animation's
//   times and places, every moment of them, are held to the JSON's.
// - A simulated track (#1091, ADR-480): each format marks it as simulated and marks no log's track
//   so, says in words what the JSON says was assumed, and draws its line dashed. Each attitude it
//   turns the marker by takes the rocket's nose and its side where the JSON's quaternion does.
// - Each track is one color in CZML and in glTF, as a screen shows it, and has a place at each end of
//   the dates CZML gives it.
//
// Usage: node read_back.mjs SCHEMA FOLDER. Each NAME.json in FOLDER has a NAME.czml and NAME.gltf.
// Prints one JSON line a ghost; exits 1 on any failure.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { ColorUtils, NodeIO, Primitive } from "@gltf-transform/core";
import { Ajv2020 } from "ajv/dist/2020.js";
import {
  Cartesian3,
  ColorMaterialProperty,
  CzmlDataSource,
  JulianDate,
  Matrix3,
  Matrix4,
  PolylineDashMaterialProperty,
  Transforms,
} from "cesium";
import validator from "gltf-validator";

// Cesium's scene code names the browser's Image when it builds a path's material; nothing here
// draws, so an empty stand-in lets the data source load in Node.
globalThis.Image ??= class {};

const [schemaPath, folder] = process.argv.slice(2);
const validate = new Ajv2020({ strict: false, allErrors: true }).compile(
  JSON.parse(readFileSync(schemaPath, "utf8")),
);

// Far under any log's resolution. Cesium's clock and its interpolation came within about 1 mm on
// these logs, where a track moves at 300 m/s; a 32-bit float holds about 2 mm at 30 km, and about
// 0.06 ms at 1,000 s.
const CZML_M = 0.01;
const GLTF_M = 0.01;
const GLTF_S = 0.001;
// How far a direction may be from the JSON's, as the length between two unit vectors: a 32-bit
// float's rounding, and a rocket's roll over the few microseconds Cesium's clock is off by.
const TURN = 0.001;
// How far a quaternion's length in the JSON may be from 1: its numbers are written in full.
const UNIT = 1e-9;

// Whether the JSON marks `track` as a simulated flight's: an object that says what flew, or null for a
// log's. The schema lets a file from before the mark leave it out, and a file written now has it, so a
// missing one is an error and not a mark.
function isSimulated(track) {
  if (track.simulated === null) return false;
  if (typeof track.simulated?.design !== "string") throw new Error(`JSON: ${track.name} has no mark`);
  return true;
}

// What the writers draw where the JSON holds a null: the nearest value before it, or else the
// first there is, or else 0. This is the format's rule, restated here so a change has to be made
// on both sides.
function filled(values) {
  let held = values.find((v) => v !== null) ?? 0;
  return values.map((v) => (held = v ?? held));
}

// A track has a height at every moment or at none, and its source says which; only a track with
// none is drawn at 0.
function drawn(track) {
  const known = track.up_m.filter((v) => v !== null).length;
  const none = track.up_from === "unknown";
  if (known !== (none ? 0 : track.up_m.length)) {
    throw new Error(`JSON: ${track.name} holds ${known} heights of ${track.up_m.length} from ${track.up_from}`);
  }
  const east = filled(track.east_m);
  const north = filled(track.north_m);
  return track.time_s.map((t, i) => [t, east[i], north[i], track.up_m[i] ?? 0]);
}

// Where a unit quaternion [w, x, y, z] takes a vector: v + 2u × (u × v + wv), with u its axis part.
function turned([w, x, y, z], [a, b, c]) {
  const cross = (p, q) => [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
  const inner = cross([x, y, z], [a, b, c]).map((v, i) => v + w * [a, b, c][i]);
  return cross([x, y, z], inner).map((v, i) => [a, b, c][i] + 2 * v);
}

// The rocket's nose is its own +z, and its side here its own +x: each as the file has it, held to
// where the JSON's quaternion takes it.
const NOSE = [0, 0, 1];
const SIDE = [1, 0, 0];
function held(what, got, want) {
  const off = Math.hypot(...got.map((v, i) => v - want[i]));
  if (!(off <= TURN)) throw new Error(`${what} is ${off} from the JSON's`);
}

// The moments a track's attitude is known, each with its quaternion.
function attitudes(track) {
  return (track.attitude_wxyz ?? []).flatMap((q, i) => {
    if (q === null) return [];
    const length = Math.hypot(...q);
    if (!(Math.abs(length - 1) <= UNIT)) {
      throw new Error(`JSON: ${track.name}'s attitude at ${track.time_s[i]} s is ${length} long`);
    }
    return [[track.time_s[i], q]];
  });
}

// What a simulated track's text must say, and a log's mustn't.
function checkWords(what, track, words) {
  const simulated = track.simulated;
  if (words.includes("a flight simulated by HPR Sim, not a measured one") !== (simulated !== null)) {
    throw new Error(`${what}: ${track.name}'s text and the JSON differ on whether it is simulated`);
  }
  for (const said of [...(simulated?.assumed ?? []), ...(simulated?.cautions ?? [])]) {
    if (!words.includes(said)) throw new Error(`${what}: ${track.name}'s text leaves out: ${said}`);
  }
}

async function readCzml(ghost, text) {
  const data = await CzmlDataSource.load(JSON.parse(text));
  const { latitude_deg: lat, longitude_deg: lon, height_m: h } = ghost.pad;
  const origin = Cartesian3.fromDegrees(lon ?? 0, lat ?? 0, h ?? 0);
  const toPad = Matrix4.inverse(
    Transforms.eastNorthUpToFixedFrame(origin),
    new Matrix4(),
  );
  const epoch = JulianDate.fromIso8601("2000-01-01T12:00:00Z");
  const packets = JSON.parse(text);
  // The file's epoch is liftoff, or with none the first moment.
  const zero = ghost.tracks.some((t) => t.synced) ? 0 : Math.min(...ghost.tracks.map((t) => t.time_s[0]));
  let moments = 0;
  ghost.tracks.forEach((track, index) => {
    const entity = data.entities.getById(`track-${index + 1}`);
    if (!entity) throw new Error(`CZML: no track-${index + 1}`);
    // Whenever Cesium shows a track it has a place to fly to: at both ends of its dates, and so at
    // the moment the file opens on.
    const { start, stop } = entity.availability.get(0);
    for (const end of [start, stop]) {
      if (!entity.position.getValue(end)) throw new Error(`CZML: ${track.name} has no place at ${JulianDate.toIso8601(end)}`);
    }
    if (entity.name !== track.name) throw new Error(`CZML: its name is ${entity.name}`);
    const points = drawn(track);
    // Cesium answers for any time asked, so the file's own count shows a sample the JSON lacks.
    const packet = packets.find((p) => p.id === `track-${index + 1}`);
    if (packet.position.cartesian.length !== 4 * points.length) {
      throw new Error(`CZML: ${track.name} holds ${packet.position.cartesian.length / 4} samples for ${points.length} moments`);
    }
    for (const [t, east, north, up] of points) {
      const at = JulianDate.addSeconds(epoch, t - zero, new JulianDate());
      if (!entity.isAvailable(at)) throw new Error(`CZML: ${track.name} not available at ${t} s`);
      const place = entity.position.getValue(at);
      if (!place) throw new Error(`CZML: ${track.name} has no position at ${t} s`);
      const enu = Matrix4.multiplyByPoint(toPad, place, new Cartesian3());
      const off = Math.hypot(enu.x - east, enu.y - north, enu.z - up);
      if (!(off <= CZML_M)) {
        throw new Error(`CZML: ${track.name} at ${t} s is ${off} m from the JSON's`);
      }
      moments += 1;
    }
    const simulated = isSimulated(track);
    if (entity.properties.simulated.getValue(epoch) !== simulated) {
      throw new Error(`CZML: ${track.name} isn't marked as the JSON has it`);
    }
    const Line = simulated ? PolylineDashMaterialProperty : ColorMaterialProperty;
    if (!(entity.path.material instanceof Line)) throw new Error(`CZML: ${track.name}'s line is another's`);
    checkWords("CZML", track, packet.description.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&"));
    // Cesium's own quaternion for each moment, as its scene turns a body by it: in the pad's frame,
    // the nose and the side. After the last one known, it holds that.
    const known = attitudes(track);
    if ((entity.orientation === undefined) !== (known.length === 0)) {
      throw new Error(`CZML: ${track.name} turns, and the JSON has ${known.length} attitudes`);
    }
    const last = known.at(-1);
    const rows = last ? [...known, [track.time_s.at(-1), last[1]]] : [];
    if (last && packet.orientation.unitQuaternion.length !== 5 * known.length) {
      throw new Error(`CZML: ${track.name} holds other attitudes than the JSON's ${known.length}`);
    }
    for (const [t, q] of rows) {
      const at = JulianDate.addSeconds(epoch, t - zero, new JulianDate());
      const turn = Matrix3.fromQuaternion(entity.orientation.getValue(at));
      for (const axis of [NOSE, SIDE]) {
        const fixed = Matrix3.multiplyByVector(turn, new Cartesian3(...axis), new Cartesian3());
        const enu = Matrix4.multiplyByPointAsVector(toPad, fixed, new Cartesian3());
        held(`CZML: ${track.name}'s ${axis === NOSE ? "nose" : "side"} at ${t} s`, [enu.x, enu.y, enu.z], turned(q, axis));
      }
    }
  });
  return moments;
}

async function readGltf(ghost, text, czml) {
  const bytes = new TextEncoder().encode(text);
  const report = await validator.validateBytes(bytes, { uri: "ghost.gltf" });
  if (report.issues.numErrors > 0) {
    const first = report.issues.messages.find((m) => m.severity === 0);
    throw new Error(`glTF-Validator: ${report.issues.numErrors} errors, first ${JSON.stringify(first)}`);
  }
  const document = await new NodeIO().readJSON({
    json: JSON.parse(text),
    resources: {},
  });
  const [animation] = document.getRoot().listAnimations();
  const channels = animation.listChannels();
  // One that moves each track, and one that turns each with an attitude.
  const turning = ghost.tracks.filter((track) => attitudes(track).length > 0).length;
  if (channels.length !== ghost.tracks.length + turning) {
    throw new Error(`glTF: ${channels.length} channels for ${ghost.tracks.length} tracks, ${turning} turning`);
  }
  const channelOf = (track, index, path) => {
    // Two tracks can share a name, so the node is found by its place in the file, then named.
    const node = nodes[2 * index + 1];
    if (node.getName() !== `${track.name} marker`) throw new Error(`glTF: ${track.name}'s node is ${node.getName()}`);
    return channels.find((c) => c.getTargetNode() === node && c.getTargetPath() === path);
  };
  const zero = Math.min(...ghost.tracks.map((t) => t.time_s[0]));
  const stated = document.getRoot().getExtras().first_moment_s;
  if (stated !== zero) throw new Error(`glTF: the first moment is ${stated}, the JSON's ${zero}`);
  const nodes = document.getRoot().listNodes();
  let [moments, turns] = [0, 0];
  ghost.tracks.forEach((track, index) => {
    const moving = channelOf(track, index, "translation");
    if (!moving) throw new Error(`glTF: nothing moves ${track.name}`);
    const sampler = moving.getSampler();
    const times = sampler.getInput().getArray();
    const places = sampler.getOutput().getArray();
    const points = drawn(track);
    if (sampler.getInterpolation() !== "LINEAR") throw new Error(`glTF: ${track.name} isn't linear`);
    if (times.length !== points.length) {
      throw new Error(`glTF: ${track.name} holds ${times.length} of ${points.length} moments`);
    }
    // The path's line holds the same places as the marker's moves.
    const path = nodes[2 * index];
    const drawnBy = path.getMesh().listPrimitives()[0];
    const line = path.getName() === `${track.name} path` && drawnBy.getAttribute("POSITION").getArray();
    if (!line || line.length !== places.length || line.some((v, i) => v !== places[i])) {
      throw new Error(`glTF: ${track.name}'s path isn't its marker's`);
    }
    for (let i = 0; i < times.length; i += 1) {
      const t = times[i] + zero;
      const [time, east, north, up] = points[i];
      if (Math.abs(time - t) > GLTF_S) throw new Error(`glTF: ${track.name} has a moment ${t} s the JSON hasn't`);
      const off = Math.hypot(places[3 * i] - east, places[3 * i + 1] - up, places[3 * i + 2] + north);
      if (!(off <= GLTF_M)) throw new Error(`glTF: ${track.name} at ${t} s is ${off} m from the JSON's`);
      moments += 1;
    }
    const simulated = isSimulated(track);
    for (const node of [path, nodes[2 * index + 1]]) {
      if (node.getExtras().simulated !== simulated) throw new Error(`glTF: ${node.getName()} isn't marked as the JSON has it`);
    }
    checkWords("glTF", track, path.getExtras().description);
    // The line and the marker are of the color CZML gives the track, which is the screen's own: glTF
    // holds it in linear light. And no metal, which is near black with nothing to mirror.
    const packet = czml.find((p) => p.id === `track-${index + 1}`);
    const [r, g, b] = packet.point.color.rgba;
    const [line3d] = Object.values(packet.path.material);
    for (const { color } of [line3d, packet.cylinder?.material.solidColor ?? packet.point]) {
      if (![r, g, b].every((v, i) => v === color.rgba[i])) throw new Error(`CZML: ${track.name} is of two colors, ${[r, g, b]} and ${color.rgba}`);
    }
    for (const node of [path, nodes[2 * index + 1]]) {
      const material = node.getMesh().listPrimitives()[0].getMaterial();
      const shown = ColorUtils.convertLinearToSRGB(material.getBaseColorFactor(), [0, 0, 0]).map((v) => Math.round(255 * v));
      if (![r, g, b].every((v, i) => v === shown[i])) throw new Error(`glTF: ${node.getName()} is ${shown}, and CZML's is ${[r, g, b]}`);
      if (material.getMetallicFactor() !== 0) throw new Error(`glTF: ${node.getName()} is a metal`);
    }
    // A log's line is one strip; a simulated one's is dashed: pairs of neighbors, about half of them.
    const mode = drawnBy.getMode();
    if (mode !== (simulated ? Primitive.Mode.LINES : Primitive.Mode.LINE_STRIP)) {
      throw new Error(`glTF: ${track.name}'s line is of mode ${mode}`);
    }
    if (simulated) {
      const pairs = drawnBy.getIndices().getArray();
      const share = pairs.length / 2 / (times.length - 1);
      const joined = pairs.every((v, i) => (i % 2 === 0 ? v < times.length - 1 : v === pairs[i - 1] + 1));
      if (!joined || !(share > 0.4 && share < 0.6)) throw new Error(`glTF: ${track.name}'s dashes cover ${share} of its line`);
    }
    const known = attitudes(track);
    const turner = channelOf(track, index, "rotation");
    if ((turner === undefined) !== (known.length === 0)) {
      throw new Error(`glTF: ${track.name} turns, and the JSON has ${known.length} attitudes`);
    }
    if (known.length === 0) return;
    if (turner.getSampler().getInterpolation() !== "LINEAR") throw new Error(`glTF: ${track.name}'s turn isn't linear`);
    const at = turner.getSampler().getInput().getArray();
    const quaternions = turner.getSampler().getOutput().getArray();
    if (at.length !== known.length) throw new Error(`glTF: ${track.name} holds ${at.length} of ${known.length} attitudes`);
    known.forEach(([t, q], i) => {
      if (Math.abs(at[i] + zero - t) > GLTF_S) throw new Error(`glTF: ${track.name} has an attitude at ${at[i] + zero} s the JSON hasn't`);
      const [x, y, z, w] = quaternions.subarray(4 * i, 4 * i + 4);
      // The mesh's own +y is the rocket's nose and its +x the side; the scene's axes are east, up
      // and south.
      for (const [axis, own] of [[NOSE, [0, 1, 0]], [SIDE, [1, 0, 0]]]) {
        const [east, up, south] = turned([w, x, y, z], own);
        held(`glTF: ${track.name}'s ${axis === NOSE ? "nose" : "side"} at ${t} s`, [east, -south, up], turned(q, axis));
      }
      turns += 1;
    });
  });
  return { moments, turns, warnings: report.issues.numWarnings };
}

let failed = 0;
const names = readdirSync(folder).filter((f) => f.endsWith(".json")).sort();
if (names.length === 0) {
  console.error(`no ghost files in ${folder}`);
  process.exit(1);
}
for (const file of names) {
  const stem = file.slice(0, -".json".length);
  try {
    const ghost = JSON.parse(readFileSync(join(folder, file), "utf8"));
    if (!validate(ghost)) throw new Error(`Ajv: ${JSON.stringify(validate.errors[0])}`);
    const drawing = readFileSync(join(folder, `${stem}.czml`), "utf8");
    const czml = await readCzml(ghost, drawing);
    const gltf = await readGltf(ghost, readFileSync(join(folder, `${stem}.gltf`), "utf8"), JSON.parse(drawing));
    console.log(JSON.stringify({ file: stem, czml_moments: czml, gltf_moments: gltf.moments, simulated: ghost.tracks.filter(isSimulated).length, attitudes: gltf.turns, gltf_warnings: gltf.warnings }));
  } catch (error) {
    failed += 1;
    console.log(JSON.stringify({ file: stem, error: String(error.message ?? error) }));
  }
}
process.exit(failed === 0 ? 0 : 1);
