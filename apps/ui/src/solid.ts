// The 3D view: the engine's same shapes, turned and extruded. Flat shades and ink edges, as a
// drawing has them. The rocket's nose is up: the body's forward axis is +y here and its x is x, so its
// y is −z, which keeps the frame right-handed and a canted fin leaning its true way.
import {
  AmbientLight,
  BackSide,
  Box3,
  BufferGeometry,
  Color,
  CylinderGeometry,
  DirectionalLight,
  DoubleSide,
  EdgesGeometry,
  ExtrudeGeometry,
  Group,
  LatheGeometry,
  LineBasicMaterial,
  LineSegments,
  type Material,
  Mesh,
  MeshLambertMaterial,
  PerspectiveCamera,
  Scene,
  ShaderMaterial,
  Shape,
  Vector2,
  Vector3,
  WebGLRenderer,
} from 'three';
import type { Drawing, DrawnPart } from './engine/types';

export interface Colors {
  background: string;
  surface: string;
  ink: string;
  selected: string;
}

/** An edge sharper than this is drawn, degrees: a fin's, a shoulder's, not a round body's facets. */
const EDGE_DEG = 30;
const AROUND = 48;
/** An outline's width, px. */
const OUTLINE_PX = 1.5;

/**
 * A round body's outline: its far side, a line's width larger all round, in ink. What the body
 * doesn't cover of it is the line.
 */
function outline(color: string): ShaderMaterial {
  return new ShaderMaterial({
    side: BackSide,
    uniforms: { ink: { value: new Color(color) }, size: { value: new Vector2(1, 1) } },
    vertexShader: `uniform vec2 size;
      void main() {
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        vec2 out_ = (projectionMatrix * vec4(normalMatrix * normal, 0.0)).xy * size;
        gl_Position.xy += normalize(out_ + 1e-6) * ${(2 * OUTLINE_PX).toFixed(1)} / size * gl_Position.w;
      }`,
    fragmentShader: `uniform vec3 ink;
      void main() {
        gl_FragColor = vec4(ink, 1.0);
        #include <colorspace_fragment>
      }`,
  });
}

export class Solid {
  private readonly renderer: WebGLRenderer;
  private readonly scene = new Scene();
  private readonly camera = new PerspectiveCamera(30, 1, 0.01, 1000);
  private readonly rocket = new Group();
  private readonly parts = new Map<string, MeshLambertMaterial>();
  private outline: ShaderMaterial | null = null;
  private colors: Colors | null = null;
  private selected: string | null = null;
  private radius = 1;
  /**
   * Around the rocket and above it, rad. It starts a sixth of a turn round, where neither three
   * fins nor four show one edge-on, which would read as a spike.
   */
  turn = -Math.PI / 3;
  tilt = 0.25;

  /** Throws where the system gives no WebGL 2, and the caller shows the side view instead. */
  constructor(canvas: HTMLCanvasElement) {
    this.renderer = new WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: false });
    const sun = new DirectionalLight(0xffffff, 1.6);
    sun.position.set(-1, 1, 2);
    this.camera.add(sun);
    this.scene.add(new AmbientLight(0xffffff, 1.7), this.camera, this.rocket);
  }

  get graphics(): string {
    const gl = this.renderer.getContext();
    const about = gl.getExtension('WEBGL_debug_renderer_info');
    return String(gl.getParameter(about ? about.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
  }

  show(drawing: Drawing, colors: Colors) {
    this.empty();
    this.colors = colors;
    this.scene.background = new Color(colors.background);
    this.outline = outline(colors.ink);
    for (const part of drawing.parts) {
      // What the airframe hides stays hidden: the side view shows it dashed.
      if (part.inside || part.shape.is === 'nothing') continue;
      const material = new MeshLambertMaterial({
        color: colors.surface,
        side: DoubleSide,
        // Edges lie on the faces: the faces give way by a hair so the ink shows whole.
        polygonOffset: true,
        polygonOffsetFactor: 1,
        polygonOffsetUnits: 1,
      });
      this.parts.set(part.id, material);
      const ink = new LineBasicMaterial({ color: colors.ink });
      for (const geometry of geometries(part)) {
        const edges = new EdgesGeometry(geometry, EDGE_DEG);
        for (const at of part.places) {
          const copy = new Group();
          copy.add(new Mesh(geometry, material), new LineSegments(edges, ink));
          if (part.shape.is !== 'fins') copy.add(new Mesh(geometry, this.outline));
          copy.rotation.y = at.roll_rad;
          copy.position.set(at.offset_m[0]!, -at.aft_m, -at.offset_m[1]!);
          this.rocket.add(copy);
        }
      }
    }
    const box = new Box3().setFromObject(this.rocket);
    const middle = box.getCenter(new Vector3());
    this.radius = Math.max(box.getSize(new Vector3()).length() / 2, 0.01);
    this.rocket.position.copy(middle).negate();
    this.select(this.selected);
  }

  select(part: string | null) {
    this.selected = part;
    if (!this.colors) return;
    for (const [id, material] of this.parts) {
      material.color.set(id === part ? this.colors.selected : this.colors.surface);
    }
  }

  /** Draws at `width` by `height` CSS pixels, with the whole rocket in view from any side. */
  draw(width: number, height: number) {
    this.renderer.setPixelRatio(devicePixelRatio);
    this.renderer.setSize(width, height, false);
    this.outline?.uniforms.size!.value.set(width, height);
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    const half = (this.camera.fov * Math.PI) / 360;
    // A ball around the rocket fits the narrower of the two angles of view, with room to spare.
    const narrow = Math.min(half, Math.atan(Math.tan(half) * this.camera.aspect));
    const away = (1.05 * this.radius) / Math.sin(narrow);
    this.camera.near = away - 1.1 * this.radius;
    this.camera.far = away + 1.1 * this.radius;
    this.camera.updateProjectionMatrix();
    this.camera.position.set(
      away * Math.cos(this.tilt) * Math.sin(this.turn),
      away * Math.sin(this.tilt),
      away * Math.cos(this.tilt) * Math.cos(this.turn),
    );
    this.camera.lookAt(0, 0, 0);
    this.renderer.render(this.scene, this.camera);
  }

  /** The share of pixels that aren't the background, read back from the picture just drawn. */
  solidShare(width: number, height: number): number {
    this.draw(width, height);
    const gl = this.renderer.getContext();
    // A shader this system's graphics can't compile leaves its part out and says so only here.
    const error = gl.getError();
    if (error !== gl.NO_ERROR) throw new Error(`the 3D view drew with graphics error ${error}`);
    const [w, h] = [gl.drawingBufferWidth, gl.drawingBufferHeight];
    const pixels = new Uint8Array(w * h * 4);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
    const corner = [pixels[0]!, pixels[1]!, pixels[2]!];
    let solid = 0;
    for (let at = 0; at < pixels.length; at += 4) {
      const far = corner.reduce((sum, value, c) => sum + Math.abs(pixels[at + c]! - value), 0);
      if (far > 12) solid += 1;
    }
    return solid / (w * h);
  }

  private empty() {
    this.rocket.traverse((item) => {
      if (item instanceof Mesh || item instanceof LineSegments) {
        (item.geometry as BufferGeometry).dispose();
        (item.material as Material).dispose();
      }
    });
    this.rocket.clear();
    this.rocket.position.set(0, 0, 0);
    this.parts.clear();
  }

  free() {
    this.empty();
    this.renderer.dispose();
  }
}

/** One copy's solids, its stations along −y. */
function geometries(part: DrawnPart): BufferGeometry[] {
  const { shape } = part;
  switch (shape.is) {
    case 'nothing':
      return [];
    case 'turned': {
      const outline = shape.profile_m.map(([s, r]) => new Vector2(Math.max(r!, 0), -s!));
      const [first, last] = [outline[0], outline.at(-1)];
      // Closed ends, so a tube cut short isn't a hole.
      if (first && first.x > 0) outline.unshift(new Vector2(0, first.y));
      if (last && last.x > 0) outline.push(new Vector2(0, last.y));
      // Aft to fore, which turns its faces outward.
      return [new LatheGeometry(outline.reverse(), AROUND)];
    }
    case 'fins':
      return shape.angles_rad.map((angle) => {
        const outline = new Shape(shape.outline_m.map(([s, h]) => new Vector2(h!, -s!)));
        const fin = new ExtrudeGeometry(outline, { depth: shape.thickness_m, bevelEnabled: false });
        fin.translate(0, 0, -shape.thickness_m / 2);
        if (shape.cant_rad !== 0) {
          // About the span, through the root's middle: a positive cant turns fin 0's leading edge
          // toward the body's −y, which is +z here (docs/physics/frames.md).
          const stations = shape.outline_m.map(([s]) => s!);
          const middle = (Math.min(...stations) + Math.max(...stations)) / 2;
          fin.translate(0, middle, 0).rotateX(shape.cant_rad).translate(0, -middle, 0);
        }
        return fin.rotateY(angle);
      });
    case 'post': {
      const radius = shape.diameter_m / 2;
      const button = new CylinderGeometry(radius, radius, shape.height_m, AROUND / 2);
      button.rotateZ(-Math.PI / 2);
      button.translate(shape.foot_m + shape.height_m / 2, -shape.station_m, 0);
      return [button.rotateY(shape.angle_rad)];
    }
  }
}
