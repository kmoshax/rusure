import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import geometry from "./model/scene.json";
import armsUrl from "./model/arms.glb?url";
import staticUrl from "./model/static.glb?url";
import tiltUrl from "./model/tilt.glb?url";
import { PAGE_WIDTH_MM, PAGE_HEIGHT_MM, PIXELS_PER_MM, pageToRobot, type PaperSurface } from "../paper";

const VIEW_FOV_DEG = 35;
const CAMERA_FAR = 5000;
const MAX_PIXEL_RATIO = 2;
const HOME_VIEW = { position: new THREE.Vector3(-170, -260, 230), target: new THREE.Vector3(-30, 21, -5) };
const TOP_VIEW_HEIGHT = 380;
const CAMERA_FLY_RATE = 2.2;
const WIDE_ASPECT = 1.4;
const PAPER_COLOR = "#fbfaf6";
const PAPER_LIFT_MM = 0.15;
const PEN_LIFT_SMOOTHING = 0.35;
const PARK_POSE = [45, 25, 90, 90] as const;
const MOVING_PARTS = ["arm", "link_bottom", "link_top", "tube_lock", "arm_lock", "pen"] as const;

type ToModel = (x: number, y: number) => THREE.Vector2;

export type Twin = Awaited<ReturnType<typeof createTwin>>;

const gltfLoader = new GLTFLoader();
const loadGlb = async (url: string) => (await gltfLoader.loadAsync(url)).scene;

function addLights(scene: THREE.Scene) {
  scene.add(new THREE.HemisphereLight(0xffffff, 0x8a8f99, 1.6));
  const sun = new THREE.DirectionalLight(0xffffff, 2.0); sun.position.set(-150, -200, 320); scene.add(sun);
  const fill = new THREE.DirectionalLight(0xfff1e0, 0.6); fill.position.set(200, 150, 120); scene.add(fill);
}

function addPaper(scene: THREE.Scene, toModel: ToModel, paperZ: number): PaperSurface {
  const canvas = document.createElement("canvas");
  canvas.width = PAGE_WIDTH_MM * PIXELS_PER_MM;
  canvas.height = PAGE_HEIGHT_MM * PIXELS_PER_MM;
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  const origin = toModel(...pageToRobot(0, 0)), alongU = toModel(...pageToRobot(PAGE_WIDTH_MM, 0)), alongV = toModel(...pageToRobot(0, PAGE_HEIGHT_MM));
  const mesh = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshBasicMaterial({ map: texture }));
  const ex = new THREE.Vector3(alongU.x - origin.x, alongU.y - origin.y, 0), ey = new THREE.Vector3(alongV.x - origin.x, alongV.y - origin.y, 0);
  const corner = new THREE.Vector3(origin.x, origin.y, paperZ + PAPER_LIFT_MM);
  const matrix = new THREE.Matrix4().makeBasis(ex, ey.clone().negate(), new THREE.Vector3(0, 0, 1));
  matrix.setPosition(corner.clone().add(ex.clone().multiplyScalar(.5)).add(ey.clone().multiplyScalar(.5)));
  mesh.matrixAutoUpdate = false; mesh.matrix.copy(matrix); scene.add(mesh);
  const context = canvas.getContext("2d")!;
  return {
    context,
    refresh: () => { texture.needsUpdate = true; },
    clear: () => { context.fillStyle = PAPER_COLOR; context.fillRect(0, 0, canvas.width, canvas.height); texture.needsUpdate = true; },
  };
}

function placeOn(part: THREE.Object3D, origin: THREE.Vector2, toward: THREE.Vector2, z: number) {
  const d = toward.clone().sub(origin);
  part.position.set(origin.x, origin.y, z);
  part.rotation.set(0, 0, Math.atan2(d.y, d.x) - Math.PI / 2);
}

function createOrbitView() {
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, MAX_PIXEL_RATIO));
  const camera = new THREE.PerspectiveCamera(VIEW_FOV_DEG, 1, 1, CAMERA_FAR);
  camera.up.set(0, 0, 1);
  camera.position.copy(HOME_VIEW.position);
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.target.copy(HOME_VIEW.target);
  controls.enableDamping = true;
  return { renderer, camera, controls };
}

export async function createTwin(stage: HTMLElement) {
  const [moving, staticBody, tiltingBody] = await Promise.all([armsUrl, staticUrl, tiltUrl].map(loadGlb));
  const { L1, L2 } = geometry;
  const toModel: ToModel = (x, y) => new THREE.Vector2(geometry.servo_x - y, geometry.box_w / 2 + x);
  const elbows = (left: number, right: number): [[number, number], [number, number]] => {
    left *= Math.PI / 180; right *= Math.PI / 180;
    return [[L1 / 2 + L2 * Math.sin(left), L2 * Math.cos(left)], [-(L1 / 2 + L2 * Math.sin(right)), -L2 * Math.cos(right)]];
  };

  const scene = new THREE.Scene();
  addLights(scene);
  scene.add(staticBody);
  const paper = addPaper(scene, toModel, geometry.paper_z);

  const pivot = new THREE.Group(); pivot.position.set(geometry.hinge.x, 0, geometry.hinge.z); scene.add(pivot);
  const body = new THREE.Group(); body.position.set(-geometry.hinge.x, 0, -geometry.hinge.z); pivot.add(body); body.add(tiltingBody);
  const source = Object.fromEntries(MOVING_PARTS.map((n) => [n, moving.getObjectByName(n)!])) as Record<(typeof MOVING_PARTS)[number], THREE.Object3D>;
  const parts = { armA: source.arm.clone(), armB: source.arm.clone(), linkA: source.link_bottom.clone(), linkB: source.link_top.clone(),
                  lockA: source.arm_lock.clone(), lockB: source.arm_lock.clone(), tube: source.tube_lock.clone(), pen: source.pen.clone() };
  Object.values(parts).forEach((o) => { o.position.set(0, 0, 0); o.rotation.set(0, 0, 0); body.add(o); });

  const { renderer, camera, controls } = createOrbitView();
  stage.prepend(renderer.domElement);

  const pose = (penX: number, penY: number, left: number, right: number, penDown: boolean, snap = false) => {
    const [elbowA, elbowB] = elbows(left, right), z = geometry.z;
    const eA = toModel(...elbowA), eB = toModel(...elbowB), pen = toModel(penX, penY);
    placeOn(parts.armA, toModel(L1 / 2, 0), eA, z.arm.z); placeOn(parts.armB, toModel(-L1 / 2, 0), eB, z.arm.z);
    placeOn(parts.linkA, pen, eA, z.link_bottom.z); placeOn(parts.linkB, pen, eB, z.link_top.z);
    placeOn(parts.lockA, eA, toModel(L1 / 2, 0), z.arm_lock.z_a); placeOn(parts.lockB, eB, toModel(-L1 / 2, 0), z.arm_lock.z_b);
    placeOn(parts.tube, pen, eA, z.tube_lock.z); parts.pen.position.set(pen.x, pen.y, z.pen.z);
    const tilt = penDown ? 0 : THREE.MathUtils.degToRad(geometry.lift_deg);
    pivot.rotation.y = snap ? tilt : pivot.rotation.y + (tilt - pivot.rotation.y) * PEN_LIFT_SMOOTHING;
  };
  pose(...PARK_POSE, false, true);
  paper.clear();

  const resize = () => {
    const rect = stage.getBoundingClientRect(); if (!rect.width || !rect.height) return;
    renderer.setSize(rect.width, rect.height); camera.aspect = rect.width / rect.height;
    // Keep the horizontal field of view on narrow screens so the robot stays in frame.
    const verticalFov = VIEW_FOV_DEG * Math.PI / 180;
    camera.fov = camera.aspect >= WIDE_ASPECT ? VIEW_FOV_DEG : 2 * Math.atan(Math.tan(verticalFov / 2) * WIDE_ASPECT / camera.aspect) * 180 / Math.PI;
    camera.updateProjectionMatrix();
  };
  new ResizeObserver(resize).observe(stage); resize();

  let flight: { p0: THREE.Vector3; t0: THREE.Vector3; p1: THREE.Vector3; t1: THREE.Vector3; k: number } | null = null;
  const flyTo = (position: THREE.Vector3, target: THREE.Vector3) => { flight = { p0: camera.position.clone(), t0: controls.target.clone(), p1: position, t1: target, k: 0 }; };

  return {
    pose,
    paper,
    flyHome: () => flyTo(HOME_VIEW.position.clone(), HOME_VIEW.target.clone()),
    flyTop: () => flyTo(new THREE.Vector3(HOME_VIEW.target.x, HOME_VIEW.target.y - 1, TOP_VIEW_HEIGHT), HOME_VIEW.target.clone()),
    render(dt: number) {
      if (flight) {
        flight.k = Math.min(1, flight.k + dt * CAMERA_FLY_RATE);
        const eased = 1 - Math.pow(1 - flight.k, 3);
        camera.position.lerpVectors(flight.p0, flight.p1, eased); controls.target.lerpVectors(flight.t0, flight.t1, eased);
        if (flight.k >= 1) flight = null;
      }
      controls.update(); renderer.render(scene, camera);
    },
  };
}
