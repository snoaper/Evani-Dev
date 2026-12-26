// All renderers receive the same constructors, inputs and animation ticks.
// Geometry, texture pixels and transforms are checked in compare.test.mjs.
export const scenes = ['draws', 'instances', 'harbor', 'surfaces'];
export const allScenes = [...scenes, 'moving', 'materials'];

export function gridSize(name, override) {
  if (!['draws', 'instances', 'moving', 'materials'].includes(name)) return 0;
  const n = override ?? (name === 'instances' ? 128 : 32);
  const limit = name === 'instances' ? 512 : 128;
  if (!Number.isInteger(n) || n < 8 || n > limit) {
    throw new Error('Use an integer --grid from 8 to ' + limit + ' for ' + name);
  }
  return n;
}

function texture(T, size, pixel, srgb = false) {
  const rgba = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; ++y) {
    for (let x = 0; x < size; ++x) rgba.set([...pixel(x, y), 255], 4 * (y * size + x));
  }
  const image = new T.DataTexture(rgba, size, size);
  image.colorSpace = srgb ? T.SRGBColorSpace : T.NoColorSpace;
  image.generateMipmaps = true;
  image.magFilter = T.LinearFilter;
  image.minFilter = T.LinearMipmapLinearFilter;
  image.needsUpdate = true;
  return image;
}

function panel(T) {
  return texture(T, 128, (x, y) => {
    const u = Math.min(x, 127 - x), v = Math.min(y, 127 - y);
    const groove = Math.min(u, v);
    const rivet = (u - 7) ** 2 + (v - 7) ** 2 < 7;
    const value = rivet ? 252 : groove < 3 ? 95 : groove < 11 ? 215 :
      Math.abs(u - v) < 4 ? 247 : x % 17 < 3 ? 167 : 226;
    return [value, value, value];
  }, true);
}

function field(T, scene, camera, name, n) {
  const instanced = name === 'instances';
  const map = panel(T);
  const tones = [0x078880, 0x9fe0bb, 0x166074, 0xffc258, 0xfd6f4a, 0xf4eee2];
  const geometry = new T.BoxGeometry();
  const shapes = name === 'moving' ?
    [geometry, new T.CylinderGeometry(0.5, 0.5, 1, 8), new T.SphereGeometry(0.5, 8, 6)] : [geometry];
  const animated = [];
  const floor = panel(T);
  floor.wrapS = floor.wrapT = T.RepeatWrapping;
  floor.repeat.set(32, 32);
  const ground = new T.Mesh(geometry,
    new T.MeshStandardMaterial({ color: 0x254967, map: floor, roughness: 0.74, metalness: 0.1 }));
  ground.position.y = -2.7;
  ground.scale.set(96, 1, 96);
  scene.add(ground);
  const materials = tones.map(color => new T.MeshStandardMaterial({ color, map, metalness: 0.18, roughness: 0.52 }));
  const batch = instanced && new T.InstancedMesh(geometry,
    new T.MeshStandardMaterial({ map, metalness: 0.18, roughness: 0.52 }), n * n);
  const pose = new T.Object3D();
  for (let j = 0; j < n; ++j) {
    for (let i = 0; i < n; ++i) {
      const x = (i + 0.5) / n - 0.5, z = (j + 0.5) / n - 0.5;
      const wave = Math.sin(9 * x + 7 * z) + Math.cos(13 * z - 4 * x);
      const mat = materials[Math.floor((wave + 2.01) * 2 + i / 5) % tones.length];
      const index = j * n + i;
      const obj = batch ? pose : new T.Mesh(shapes[Math.floor(index / 8) % shapes.length], mat);
      obj.position.set(44 * x, wave * 0.67, 32 * z);
      obj.rotation.y = 0.16 * wave;
      obj.scale.set(35 / n, (30 + wave * 9) / n, 25 / n);
      if (batch) {
        obj.updateMatrix();
        batch.setMatrixAt(j * n + i, obj.matrix);
        batch.setColorAt(j * n + i, mat.color);
      } else {
        if (name === 'materials' || name === 'moving') {
          if (name === 'materials') {
            obj.material = new T.MeshStandardMaterial({ color: mat.color, map, metalness: (index + 1) / (n * n + 1) });
          }
          animated.push({ obj, wave, color: mat.color, phase: x * 14 + z * 9 });
        }
        scene.add(obj);
      }
    }
  }
  if (batch) {
    batch.instanceMatrix.needsUpdate = batch.instanceColor.needsUpdate = true;
    scene.add(batch);
  }
  // A fixed camera leaves no other source of motion if per-object updates stall.
  if (animated.length) {
    camera.position.set(0, 26, 23);
    camera.lookAt(0, 0, 3.5);
    return time => {
      for (const { obj, wave, color, phase } of animated) {
        const swing = Math.sin(2.4 * time + phase);
        if (name === 'moving') {
          obj.position.y = wave * 0.67 + swing * 0.6;
          obj.rotation.set(swing * 0.33, wave * 0.16 + time, 0);
          obj.scale.y = (30 + wave * 9 + swing * 8) / n;
        } else {
          const gain = 0.68 + swing * 0.32;
          obj.material.color.setRGB(color.r * gain, color.g * gain, color.b * gain);
          obj.material.roughness = 0.54 + swing * 0.36;
        }
      }
    };
  }
  return time => {
    camera.position.set(4 * Math.sin(time), 26, 22 + Math.cos(time));
    camera.lookAt(0, 0, 3.5);
  };
}

function surfaces(T, scene, camera) {
  const orm = texture(T, 256, (x, y) => [
    190 + 62 * Math.cos(x * Math.PI / 32),
    103 + 80 * Math.sin(y * Math.PI / 16),
    x % 64 < 36 ? 32 : 240
  ]);
  const normalMap = texture(T, 256, (x, y) => {
    const u = 0.28 * Math.sin(x * Math.PI / 8), v = 0.35 * Math.cos(y * Math.PI / 8);
    return [128 + u * 127, 128 + v * 127, 128 + Math.sqrt(1 - u * u - v * v) * 127];
  });
  const map = panel(T);
  const balls = [];
  for (let i = 0; i < 5; ++i) {
    const material = new T.MeshStandardMaterial({
      map, color: [0xd85338, 0x43b9b2, 0xffbf55, 0xadc2db, 0xf5ebcc][i],
      roughness: 0.9, metalness: 0.9, roughnessMap: orm, metalnessMap: orm,
      aoMap: orm, normalMap, flatShading: i === 2,
    });
    const ball = new T.Mesh(new T.SphereGeometry(1, i === 2 ? 18 : 96, i === 2 ? 12 : 48), material);
    ball.position.set((i - 2) * 1.85, i % 2 ? 0.71 : -0.55, 0);
    balls.push(ball);
    scene.add(ball);
  }
  camera.position.set(0, 0.2, 6.7);
  camera.lookAt(0, 0, 0);
  return time => balls.forEach((ball, i) => { ball.rotation.y = time * 0.3 + i; });
}

// A small moving game view. Repeated details are instances, boats are
// independent hierarchies. All objects receive shadows including the water.
function harbor(T, scene, camera, sun) {
  sun.castShadow = true;
  sun.shadow.mapSize.set(1024, 1024);
  sun.shadow.bias = -0.0005;
  sun.shadow.normalBias = 0.015;
  Object.assign(sun.shadow.camera, { left: -20, right: 20, bottom: -20, top: 20, near: 1, far: 70 });
  sun.shadow.camera.updateProjectionMatrix();

  const paint = (color, options) => new T.MeshStandardMaterial({ color, roughness: 0.68, ...options });
  const white = paint(0xffefd0), red = paint(0xe85236), teal = paint(0x077773), blue = paint(0x244566);
  const wood = paint(0x91512e), sand = paint(0xf1ba6d), stone = paint(0x827875), roof = paint(0xbd4f39);
  const glass = paint(0x244861, { metalness: 0.6, roughness: 0.22 });
  const lamp = paint(0xffdd85, { emissive: 0xffb648 });
  const water = paint(0x187d99, { roughness: 0.29, metalness: 0.19 });
  const glint = paint(0x52bac5), crate = paint(0xffb44e, { map: panel(T) });
  const box = new T.BoxGeometry();
  function piece(parent, material, x, y, z, w, h, d, geometry = box) {
    const mesh = new T.Mesh(geometry, material);
    mesh.position.set(x, y, z);
    mesh.scale.set(w, h, d);
    mesh.castShadow = mesh.receiveShadow = true;
    parent.add(mesh);
    return mesh;
  }
  function repeated(material, placements, cast = true) {
    const objects = new T.InstancedMesh(box, material, placements.length);
    const pose = new T.Object3D();
    placements.forEach(([x, y, z, w, h, d], i) => {
      pose.position.set(x, y, z);
      pose.scale.set(w, h, d);
      pose.updateMatrix();
      objects.setMatrixAt(i, pose.matrix);
    });
    objects.instanceMatrix.needsUpdate = true;
    objects.castShadow = cast;
    objects.receiveShadow = true;
    scene.add(objects);
    return objects;
  }
  const sky = new T.Mesh(new T.SphereGeometry(90, 32, 16),
    new T.MeshBasicMaterial({ color: 0xb7e6ed, side: T.BackSide }));
  scene.add(sky);
  piece(scene, water, 0, -0.25, 0, 130, 0.5, 130).castShadow = false;
  const ripples = repeated(glint, Array.from({ length: 1250 }, (_, i) =>
    [i * 13.17 % 36 - 18, 0.008, i * 7.136 % 19 - 4.2, 0.12 + (i % 19) * 0.032, 0.01, 0.055]), false);

  piece(scene, stone, 0, 0.12, -9.5, 27, 1.04, 10.5);
  piece(scene, sand, 0, 0.68, -9.5, 27.1, 0.16, 10.6);
  const windows = [], sills = [], pilings = [];
  for (let i = 0; i < 8; ++i) {
    const x = 3.2 * (i - 3.5), levels = 2 + i % 3, h = levels * 1.35;
    piece(scene, [red, white, teal, sand][i % 4], x, 0.76 + h / 2, -9.4, 3.07, h, 4.5);
    piece(scene, roof, x, h + 0.93, -9.4, 3.18, 0.35, 4.75);
    piece(scene, white, x + 0.6, h + 1.39, -10.3, 0.42, 0.8, 0.42);
    piece(scene, wood, x, 1.41, -7.1, 0.68, 1.3, 0.12);
    for (let story = 0; story < levels; ++story) {
      for (const dx of [-0.95, 0, 0.95]) {
        if (dx === 0 && story === 0) continue;
        const y = 1.51 + story * 1.35;
        windows.push([x + dx, y, -7.11, 0.53, 0.76, 0.14]);
        sills.push([x + dx, y - 0.41, -7.06, 0.72, 0.1, 0.24], [x + dx, y, -7.02, 0.048, 0.78, 0.06]);
      }
    }
    for (let j = 0; j < 5; ++j) {
      piece(scene, j % 2 ? white : [teal, red, blue][i % 3], x + (j - 2) * 0.55,
        2.29, -6.73, 0.55, 0.105, 0.92).rotation.x = 0.3;
    }
  }
  repeated(glass, windows);
  repeated(white, sills);
  for (let i = 0; i < 6; ++i) {
    const x = 4.9 * (i - 2.5);
    piece(scene, blue, x, 1.76, -4.6, 0.072, 2, 0.072);
    piece(scene, lamp, x, 2.82, -4.6, 0.27, 0.34, 0.27);
    piece(scene, blue, x, 3.02, -4.6, 0.36, 0.08, 0.36);
    const bulb = new T.PointLight(0xffbb60, 9, 5);
    bulb.position.set(x, 2.62, -4.1);
    scene.add(bulb);
  }
  for (const x of [-9, -3.4, 4.7, 9.5]) {
    piece(scene, wood, x, 0.38, -1.55, 1.47, 0.23, 5.6);
    for (let j = 0; j < 4; ++j) {
      for (const dx of [-0.68, 0.68]) pilings.push([x + dx, 0.23, 1.09 - j * 1.57, 0.18, 1.05, 0.18]);
      piece(scene, crate, x + 0.19 * Math.cos(j * 3), 0.81, -0.28 - j * 0.88, 0.64, 0.62, 0.64);
    }
  }
  repeated(wood, pilings);

  // Tapered lighthouse with a lantern room and a projecting gallery.
  const tower = new T.Group();
  scene.add(tower);
  tower.position.set(-7.3, 0, 2.9);
  const cylinder = new T.CylinderGeometry(1, 1, 1, 32);
  piece(tower, stone, 0, 0.15, 0, 1.8, 0.92, 1.8, cylinder);
  for (let i = 0; i < 5; ++i) {
    const r = 1.05 - i * 0.1;
    piece(tower, i % 2 ? red : white, 0, 1.12 + i * 1.02, 0, 1, 1.02, 1, new T.CylinderGeometry(r - 0.1, r, 1, 32));
  }
  piece(tower, blue, 0, 5.79, 0, 0.88, 0.18, 0.88, cylinder);
  piece(tower, lamp, 0, 6.25, 0, 0.47, 0.75, 0.47, cylinder);
  piece(tower, red, 0, 6.95, 0, 0.81, 0.65, 0.81, new T.ConeGeometry(1, 1, 32));
  for (let i = 0; i < 8; ++i) {
    const angle = i * Math.PI / 4;
    piece(tower, blue, 0.5 * Math.cos(angle), 6.25, 0.5 * Math.sin(angle), 0.07, 0.78, 0.07);
  }

  const boats = [];
  const tire = new T.TorusGeometry(1, 0.32, 8, 16);
  for (let i = 0; i < 5; ++i) {
    const boat = new T.Group();
    scene.add(boat);
    boats.push(boat);
    const accent = [red, teal, blue, sand, red][i];
    piece(boat, accent, 0, 0.19, 0, 1.55, 0.56, 3.1);
    piece(boat, white, 0, 0.51, 0, 1.61, 0.15, 3.18);
    piece(boat, white, 0, 1.02, -0.28, 1.28, 0.88, 1.29);
    piece(boat, glass, 0, 1.18, -0.27, 1.31, 0.43, 1.32);
    piece(boat, accent, 0, 1.52, -0.28, 1.49, 0.15, 1.48);
    piece(boat, blue, 0.37, 1.96, -0.51, 0.07, 0.78, 0.07);
    piece(boat, red, 0.61, 2.21, -0.51, 0.48, 0.28, 0.03);
    piece(boat, crate, -0.22, 0.83, 0.92, 0.47, 0.48, 0.45);
    for (const dx of [-0.9, 0.9]) {
      for (const dz of [-1, 0, 1]) {
        piece(boat, blue, dx, 0.44, dz, 0.21, 0.21, 0.21, tire).rotation.y = Math.PI / 2;
      }
    }
  }
  return time => {
    ripples.position.x = Math.sin(time * 1.8) * 0.17;
    boats.forEach((boat, i) => {
      boat.position.set((i - 2) * 4.37 + 0.33 * Math.sin(time + i),
        Math.cos(time * 1.8 + i) * 0.04, [7, 5, 1.6, 5, 4][i] + Math.sin(time + i));
      boat.rotation.set(0.03 * Math.sin(time + i), i * 0.94 + 0.25 * Math.sin(time), 0.03 * Math.cos(time + i));
    });
    camera.position.set(5 + 2.8 * Math.sin(time * 0.6), 7.1, 14.4 + Math.cos(time));
    camera.lookAt(-1.3, 1.85, -0.2);
  };
}

export function makeScene(T, name, aspect, { hemisphere = false, grid } = {}) {
  if (!allScenes.includes(name)) throw new Error('Unknown fixture ' + name);
  const scene = new T.Scene();
  const camera = new T.PerspectiveCamera(49, aspect, 0.1, 150);
  const sun = new T.DirectionalLight(0xffedcd, 2.7);
  sun.position.set(13, 23, 14);
  // r188's HemisphereLight includes specular radiance. Use a shared
  // directional fill and rim so the two PBR implementations shade alike.
  const fill = new T.DirectionalLight(0xcce1ff, 1.65);
  fill.position.set(-7, 5, 6);
  const rim = new T.DirectionalLight(0xffdfbc, 0.9);
  rim.position.set(0, 3, -9);
  scene.add(sun);
  if (hemisphere) scene.add(new T.HemisphereLight(0xdcecff, 0xfac596, 1.53));
  else scene.add(fill, rim);
  const n = gridSize(name, grid);
  const animate = name === 'harbor' ? harbor(T, scene, camera, sun) :
    name === 'surfaces' ? surfaces(T, scene, camera) : field(T, scene, camera, name, n);
  const workload = { draws: 0, objects: 0, triangles: 0, shapes: {}, manual: {},
    shadowDraws: 0, shadowObjects: 0, shadowTriangles: 0, shadowShapes: {}, shadowManual: {}, lights: 0 };
  scene.traverse(obj => {
    if (obj.isLight) workload.lights++;
    if (!obj.isMesh) return;
    obj.frustumCulled = false; // identical submissions even at the edge of a camera or a shadow.
    const count = obj.isInstancedMesh ? obj.count : 1;
    const shape = obj.geometry.index.count / 3;
    const triangles = count * shape;
    const key = shape + 'x' + count;
    if (count > 1) workload.manual[key] = (workload.manual[key] ?? 0) + 1;
    workload.shapes[shape] = (workload.shapes[shape] ?? 0) + count;
    workload.draws++;
    workload.objects += count;
    workload.triangles += triangles;
    if (obj.castShadow) {
      workload.shadowDraws++;
      workload.shadowObjects += count;
      if (count > 1) workload.shadowManual[key] = (workload.shadowManual[key] ?? 0) + 1;
      workload.shadowShapes[shape] = (workload.shadowShapes[shape] ?? 0) + count;
      workload.shadowTriangles += triangles;
    }
  });
  if (n) {
    const blocks = Math.floor(n * n / 24), remainder = n * n % 24;
    // Blocks of eight boxes, cylinders, spheres. An incomplete final block
    // always starts at boxes. Include the 12-triangle floor in both cases.
    const expected = name === 'moving' ? 12 + blocks * 8 * (12 + 32 + 80) +
      Math.min(remainder, 8) * 12 + Math.max(0, Math.min(8, remainder - 8)) * 32 +
      Math.max(0, remainder - 16) * 80 : 12 * (n * n + 1);
    if (workload.objects !== n * n + 1 || workload.triangles !== expected ||
        workload.draws !== (name === 'instances' ? 2 : n * n + 1)) throw new Error('Grid count mismatch');
  }
  return { scene, camera, workload, animate };
}
