import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { ColormapName, mapColor } from "./colormap";

export type ViewMode = "assembly" | "floating" | "eigen";

export interface ViewerState {
  mode: ViewMode;
  positions: Float32Array;
  rest: Float32Array;
  values: Float32Array;
  vmin: number;
  vmax: number;
  cmap: ColormapName;
  showEdges: boolean;
  showGhost: boolean;
  clipAxis: "off" | "x" | "y" | "z";
  clipT: number;
  pinY: number;
  crankX: number;
  crankY: number;
  crankAngleDeg: number;
}

export class EngineViewer {
  readonly renderer: THREE.WebGLRenderer;
  readonly canvas: HTMLCanvasElement;
  private scene = new THREE.Scene();
  private camera: THREE.PerspectiveCamera;
  private controls: OrbitControls;
  private piston = new THREE.Group();
  private assembly = new THREE.Group();
  private surface: THREE.Mesh;
  private edges: THREE.LineSegments;
  private ghost: THREE.LineSegments;
  private surfaceGeo = new THREE.BufferGeometry();
  private edgeGeo = new THREE.BufferGeometry();
  private ghostGeo = new THREE.BufferGeometry();
  private clipPlane = new THREE.Plane(new THREE.Vector3(0, 0, 1), 0);
  private triangles: Uint32Array = new Uint32Array();
  private edgeIndex: Uint32Array = new Uint32Array();
  private nodeCount = 0;
  private mode: ViewMode = "assembly";

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: true,
      preserveDrawingBuffer: true,
    });
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    this.renderer.localClippingEnabled = true;
    this.renderer.setClearColor(0x080b10, 1);

    this.camera = new THREE.PerspectiveCamera(38, 1, 0.5, 4000);
    this.controls = new OrbitControls(this.camera, canvas);
    this.controls.enableDamping = true;
    this.controls.dampingFactor = 0.08;

    this.scene.add(new THREE.HemisphereLight(0xd7e6ff, 0x1a140c, 0.85));
    const key = new THREE.DirectionalLight(0xffffff, 1.15);
    key.position.set(80, 140, 90);
    this.scene.add(key);
    const fill = new THREE.DirectionalLight(0x88aacc, 0.35);
    fill.position.set(-90, 40, -60);
    this.scene.add(fill);

    const mat = new THREE.MeshPhongMaterial({
      vertexColors: true,
      side: THREE.DoubleSide,
      shininess: 28,
      specular: 0x222222,
      clippingPlanes: [this.clipPlane],
      clipShadows: true,
    });
    this.surface = new THREE.Mesh(this.surfaceGeo, mat);
    this.edges = new THREE.LineSegments(
      this.edgeGeo,
      new THREE.LineBasicMaterial({
        color: 0x0b1016,
        transparent: true,
        opacity: 0.55,
        clippingPlanes: [this.clipPlane],
      }),
    );
    this.ghost = new THREE.LineSegments(
      this.ghostGeo,
      new THREE.LineBasicMaterial({
        color: 0x8fb4c9,
        transparent: true,
        opacity: 0.28,
        clippingPlanes: [this.clipPlane],
      }),
    );
    this.piston.add(this.surface, this.edges, this.ghost);
    this.scene.add(this.piston);
    this.buildAssembly();
    this.scene.add(this.assembly);
    this.setPreset("iso");
    this.resize();
  }

  setTopology(triangles: Uint32Array, edges: Uint32Array, rest: Float32Array): void {
    this.triangles = triangles as Uint32Array;
    this.edgeIndex = edges as Uint32Array;
    this.nodeCount = rest.length / 3;
    this.surfaceGeo.setIndex(Array.from(triangles));
    this.edgeGeo.setIndex(Array.from(edges));
    this.ghostGeo.setIndex(Array.from(edges));
    const restAttr = new THREE.BufferAttribute(rest.slice(), 3);
    this.ghostGeo.setAttribute("position", restAttr);
    this.surfaceGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(rest.length), 3));
    this.surfaceGeo.setAttribute("color", new THREE.BufferAttribute(new Float32Array(rest.length), 3));
    this.edgeGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(rest.length), 3));
  }

  update(state: ViewerState): void {
    this.mode = state.mode;
    const pos = this.surfaceGeo.getAttribute("position") as THREE.BufferAttribute;
    const col = this.surfaceGeo.getAttribute("color") as THREE.BufferAttribute;
    const epos = this.edgeGeo.getAttribute("position") as THREE.BufferAttribute;
    const span = Math.max(1e-9, state.vmax - state.vmin);
    for (let i = 0; i < this.nodeCount; i++) {
      const x = state.positions[i * 3];
      const y = state.positions[i * 3 + 1];
      const z = state.positions[i * 3 + 2];
      pos.setXYZ(i, x, y, z);
      epos.setXYZ(i, x, y, z);
      const t = (state.values[i] - state.vmin) / span;
      const [r, g, b] = mapColor(state.cmap, t);
      col.setXYZ(i, r, g, b);
    }
    pos.needsUpdate = true;
    col.needsUpdate = true;
    epos.needsUpdate = true;
    this.surfaceGeo.computeVertexNormals();

    this.edges.visible = state.showEdges;
    this.ghost.visible = state.showGhost;
    this.applyClip(state);

    const assemblyOn = state.mode === "assembly";
    this.assembly.visible = assemblyOn;
    if (assemblyOn) {
      this.piston.position.set(0, state.pinY, 0);
      this.updateAssembly(state);
    } else {
      this.piston.position.set(0, 0, 0);
    }
  }

  setPreset(name: string): void {
    const target = this.mode === "assembly" ? new THREE.Vector3(0, 145, 0) : new THREE.Vector3(0, 2, 0);
    const dist = this.mode === "assembly" ? 380 : this.mode === "eigen" ? 300 : 240;
    this.controls.target.copy(target);
    if (name === "front") this.camera.position.set(target.x, target.y, target.z + dist);
    else if (name === "side") this.camera.position.set(target.x + dist, target.y, target.z);
    else if (name === "top") this.camera.position.set(target.x, target.y + dist, target.z + 0.01);
    else this.camera.position.set(target.x + dist * 0.72, target.y + dist * 0.42, target.z + dist * 0.78);
    this.controls.update();
  }

  frameMode(mode: ViewMode): void {
    this.mode = mode;
    this.setPreset("iso");
  }

  render(): void {
    this.controls.update();
    this.renderer.render(this.scene, this.camera);
  }

  resize(): void {
    const w = this.canvas.clientWidth || 800;
    const h = this.canvas.clientHeight || 600;
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / Math.max(1, h);
    this.camera.updateProjectionMatrix();
  }

  screenshot(): string {
    this.render();
    return this.canvas.toDataURL("image/png");
  }

  private applyClip(state: ViewerState): void {
    const mat = this.surface.material as THREE.MeshPhongMaterial;
    if (state.clipAxis === "off") {
      mat.clippingPlanes = [];
      (this.edges.material as THREE.LineBasicMaterial).clippingPlanes = [];
      (this.ghost.material as THREE.LineBasicMaterial).clippingPlanes = [];
      return;
    }
    const normal =
      state.clipAxis === "x"
        ? new THREE.Vector3(1, 0, 0)
        : state.clipAxis === "y"
          ? new THREE.Vector3(0, 1, 0)
          : new THREE.Vector3(0, 0, 1);
    // Clip in world space. Piston local origin shifts in assembly view.
    const originShift = state.mode === "assembly" ? state.pinY : 0;
    let coord = 0;
    if (state.clipAxis === "y") {
      const y0 = state.mode === "assembly" ? originShift - 34 : -34;
      const y1 = state.mode === "assembly" ? originShift + 36 : 36;
      coord = y0 + (y1 - y0) * state.clipT;
    } else {
      coord = -46 + 92 * state.clipT;
    }
    this.clipPlane.set(normal, -coord);
    mat.clippingPlanes = [this.clipPlane];
    (this.edges.material as THREE.LineBasicMaterial).clippingPlanes = [this.clipPlane];
    (this.ghost.material as THREE.LineBasicMaterial).clippingPlanes = [this.clipPlane];
  }

  private buildAssembly(): void {
    const liner = new THREE.Mesh(
      new THREE.CylinderGeometry(44.2, 44.2, 190, 64, 1, true),
      new THREE.MeshPhongMaterial({
        color: 0x7aa0b8,
        transparent: true,
        opacity: 0.16,
        side: THREE.DoubleSide,
        depthWrite: false,
      }),
    );
    liner.position.y = 145;
    this.assembly.add(liner);

    const steel = new THREE.MeshPhongMaterial({ color: 0xb7c0c8, shininess: 60 });
    const dark = new THREE.MeshPhongMaterial({ color: 0x6d7884, shininess: 40 });

    const crank = new THREE.Group();
    crank.name = "crank";
    const journal = new THREE.Mesh(new THREE.CylinderGeometry(16, 16, 28, 28), steel);
    journal.rotation.x = Math.PI / 2;
    crank.add(journal);
    const webL = new THREE.Mesh(new THREE.BoxGeometry(18, 62, 10), dark);
    webL.position.set(0, 18, 16);
    const webR = webL.clone();
    webR.position.z = -16;
    crank.add(webL, webR);
    const pin = new THREE.Mesh(new THREE.CylinderGeometry(12, 12, 26, 24), steel);
    pin.rotation.x = Math.PI / 2;
    pin.position.set(0, 43, 0);
    pin.name = "crank-pin";
    crank.add(pin);
    this.assembly.add(crank);

    const rod = new THREE.Mesh(new THREE.CylinderGeometry(7, 9, 145, 18), steel);
    rod.name = "rod";
    this.assembly.add(rod);

    const pinMesh = new THREE.Mesh(new THREE.CylinderGeometry(10.6, 10.6, 62, 24), steel);
    pinMesh.rotation.x = Math.PI / 2;
    pinMesh.name = "wrist";
    this.assembly.add(pinMesh);

    const grid = new THREE.GridHelper(280, 14, 0x243140, 0x18222c);
    grid.position.y = -20;
    this.assembly.add(grid);
  }

  private updateAssembly(state: ViewerState): void {
    const crank = this.assembly.getObjectByName("crank");
    // History uses +X = r sin(θ); a +Z model pin at +Y needs the opposite sense.
    if (crank) crank.rotation.z = -THREE.MathUtils.degToRad(state.crankAngleDeg);
    const rod = this.assembly.getObjectByName("rod");
    const wrist = this.assembly.getObjectByName("wrist");
    if (wrist) wrist.position.set(0, state.pinY, 0);
    if (rod) {
      const a = new THREE.Vector3(state.crankX, state.crankY, 0);
      const b = new THREE.Vector3(0, state.pinY, 0);
      const mid = a.clone().add(b).multiplyScalar(0.5);
      const dir = b.clone().sub(a);
      const len = dir.length();
      rod.position.copy(mid);
      rod.scale.set(1, len / 145, 1);
      rod.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), dir.normalize());
    }
  }
}
