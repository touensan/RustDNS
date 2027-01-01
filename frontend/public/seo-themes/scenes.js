// Homepages only. Leave the HTML illustration in place until the first frame.
const panel = document.querySelector('.vista')
// Place the live scene behind the content that owns it. Keep links above it.
const hero = panel?.closest('.bento, .hero, .intro, .lede-main, .doc-hero, .pane-in')
const toggle = panel?.querySelector('button')
if (hero && toggle) {
  hero.classList.add('landscape')
  hero.dataset.sky = panel.dataset.kind
  hero.prepend(panel)
  panel.setAttribute('aria-hidden', 'true')
  toggle.className = 'motion-setting'
  toggle.textContent = '暂停动效'
  toggle.setAttribute('aria-label', '暂停动效')
  hero.append(toggle)
}
const reduced = matchMedia('(prefers-reduced-motion: reduce)')
if (hero && toggle && !navigator.connection?.saveData && 'IntersectionObserver' in window) {
  let visible = false, running = false, paused = false, frame, last, elapsed = 0
  let draw, dispose, loading = false
  const sync = () => {
    const active = visible && !document.hidden && !paused && !reduced.matches
    toggle.hidden = !draw || reduced.matches
    if (!active) {
      cancelAnimationFrame(frame)
      running = false
      if (reduced.matches && draw) {
        dispose()
        draw = null
      }
    } else if (!draw && !loading) {
      loading = true
      import('./three-169.js').then(T => {
        if (reduced.matches) return
        ;[draw, dispose] = createScene(T, panel)
        sync()
      }).catch(() => { panel.querySelector('canvas')?.remove() })
    } else if (draw && !running) {
      running = true
      last = performance.now() - 50
      tick(performance.now())
    }
  }
  function tick(now) {
    if (!running) return
    frame = requestAnimationFrame(tick)
    if (now - last < (innerWidth < 760 ? 40 : 32)) return
    elapsed += Math.min(80, now - last) / 1000
    last = now
    draw(elapsed)
  }
  panel.addEventListener('scene-lost', () => {
    paused = true
    dispose?.()
    draw = null
    sync()
  })
  toggle.onclick = () => {
    paused = !paused
    toggle.textContent = paused ? '开启动效' : '暂停动效'
    toggle.setAttribute('aria-label', toggle.textContent)
    sync()
  }
  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; sync() }).observe(panel)
  document.addEventListener('visibilitychange', sync)
  reduced.addEventListener('change', () => { if (!reduced.matches) loading = false; sync() })
}

function createScene(T, panel) {
  const { kind, site } = panel.dataset
  const canvas = document.createElement('canvas')
  const context = canvas.getContext('webgl2', { alpha: true, antialias: true })
  if (!context) throw Error('WebGL unavailable')
  const renderer = new T.WebGLRenderer({ canvas, context, alpha: true })
  const scene = new T.Scene()
  const camera = new T.PerspectiveCamera(42, 2, .1, 100)
  camera.position.set(0, 3, 10)
  camera.lookAt(0, 1, 0)
  const group = new T.Group()
  scene.add(group)
  let seed = Number(site) * 973
  const random = () => (seed = seed * 16807 % 2147483647) / 2147483647
  const accent = new T.Color(getComputedStyle(document.body).getPropertyValue('--brand').trim())
  const tint = accent.clone().lerp(new T.Color(0x87edff), .45)
  const sun = new T.DirectionalLight(0xffefd2, 2.4)
  sun.position.set(-5, 6, 3)
  scene.add(sun, new T.HemisphereLight(0xd8efff, 0x33244b, 1.65))
  const motion = []
  function mesh(geo, color, x,y,z) {
    const obj = new T.Mesh(geo, new T.MeshStandardMaterial({color, flatShading:true, side:T.DoubleSide}))
    obj.position.set(x,y,z)
    group.add(obj)
    return obj
  }
  if (kind === 'light') {
    // Match the lantern and waterline of the 640 × 320 coastal illustration.
    const material = new T.ShaderMaterial({
      transparent:true, uniforms:{time:{value:0}},
      vertexShader:'varying vec2 v; void main(){v=uv; gl_Position=vec4(position.xy,0.,1.);}',
      fragmentShader:`varying vec2 v; uniform float time;
      void main(){
        vec2 p = (v-vec2(.73125,.7125))*vec2(2.,1.);
        float sweep = sin(.82*time)*.24;
        float beam = (1.-smoothstep(.0,.012+.11*abs(p.x),abs(p.y-p.x*sweep)))*smoothstep(-1.5,0.,p.x)*step(p.x,0.);
        float glow = .014/(.016+length(p));
        float waves = sin(v.y*330.+time*2.7+sin(v.x*55.+time)*.8);
        float glint = smoothstep(.79,1.,waves)*(1.-smoothstep(.0,.19,abs(v.x-.2+.025*sin(v.y*150.+time))))*step(v.y,.285)*smoothstep(.03,.16,v.y);
        gl_FragColor=vec4(1.,.89,.57,.53*beam+glow*(.65+.3*sin(time*2.))+.72*glint);
      }`
    })
    scene.add(new T.Mesh(new T.PlaneGeometry(2,2),material))
    motion.push(t => material.uniforms.time.value=t)
  } else if (kind === 'stars' || kind === 'spark') {
    const positions = [], colors = []
    for (let i=0;i<3200;i++) {
      const r = random()**1.5*8
      const a = i%4*Math.PI/2 + r*.68 + (random()-.5)*.8
      const y = (random()-.5)*(.45+r*.09)
      positions.push(r*Math.cos(a),y,r*Math.sin(a))
      colors.push(...tint.clone().lerp(new T.Color(0xffe6aa),random()*.8).toArray())
    }
    const geo = new T.BufferGeometry()
    geo.setAttribute('position',new T.Float32BufferAttribute(positions,3))
    geo.setAttribute('color',new T.Float32BufferAttribute(colors,3))
    const spiral = new T.Points(geo,new T.PointsMaterial({vertexColors:true,size:.043,transparent:true,blending:T.AdditiveBlending}))
    // Fine orbit lines connect the bright centre to the surrounding stars.
    for (let j=0;j<3;j++) {
      const curve = new T.EllipseCurve(0,0,6+j*1.8,2+j*.64)
      const points = curve.getPoints(160).map(p=>new T.Vector3(p.x,p.y,0))
      const ring = new T.LineLoop(new T.BufferGeometry().setFromPoints(points),
        new T.LineBasicMaterial({color:0xc2b5ff,transparent:true,opacity:.32}))
      ring.position.y=1
      ring.rotation.z=.36+j*.09
      ring.rotation.x=.46
      group.add(ring)
      const star=new T.Mesh(new T.SphereGeometry(.055+j*.012,10,8),new T.MeshBasicMaterial({color:0xffe6ae}))
      ring.add(star)
      motion.push(t=>{const p=curve.getPoint((t*.025+j*.31)%1);star.position.set(p.x,p.y,0)})
    }
    spiral.position.y=1
    spiral.rotation.order='ZXY'
    spiral.rotation.x=kind==='spark' ? 1 : .22
    spiral.rotation.z=.24
    group.add(spiral)
    motion.push(t => { spiral.rotation.y=t*.11; spiral.scale.setScalar(1+.045*Math.sin(t)) })
  } else {
    const water = ['sea','sail'].includes(kind)
    const forest = kind==='grove'
    const terrain = new T.PlaneGeometry(52,23,85,36)
    terrain.rotateX(-Math.PI/2)
    const v = terrain.attributes.position
    const heights = []
    for(let i=0;i<v.count;i++){
      const x=v.getX(i), z=v.getZ(i)
      const hills = Math.abs(Math.sin(x*.45+z*.21+Number(site))+.5*Math.cos(z*.81-x*.31))
      heights.push(water ? -.35 : -.65+(.25+hills)*Math.max(0,3-z)*(forest ? .11 : .18)+random()*.38)
    }
    const land = mesh(terrain,accent,0,0,-1)
    land.material.roughness=.54
    function shape(t) {
      for(let i=0;i<v.count;i++) v.setY(i,heights[i]+(water ? .19*Math.sin(v.getX(i)*1.6+t+v.getZ(i))+.09*Math.sin(v.getZ(i)*3-t*1.6) : 0))
      v.needsUpdate=true
      terrain.computeVertexNormals()
    }
    shape(0)
    if(water) motion.push(shape)
    if(forest) {
      const tree = new T.ConeGeometry(.52,1.9,6)
      const trees = new T.InstancedMesh(tree,new T.MeshStandardMaterial({color:0x155346,flatShading:true}),90)
      const dummy=new T.Object3D()
      for(let i=0;i<90;i++){
        const idx=85*14+Math.floor(random()*850)
        dummy.position.set(v.getX(idx),heights[idx]+.56,v.getZ(idx)-1)
        dummy.scale.setScalar(.6+random()*.85)
        dummy.updateMatrix()
        trees.setMatrixAt(i,dummy.matrix)
      }
      group.add(trees)
    }
    if(kind==='sail') {
      const sail = new T.BufferGeometry()
      sail.setAttribute('position',new T.Float32BufferAttribute([0,0,0,0,3.2,0,-1.5,0,0,.12,0,0,1.1,0,0,.12,2.4,0],3))
      const boat = mesh(sail,0xfff0ce,0,0,1)
      const hull = mesh(new T.CylinderGeometry(1,.6,.44,6),0x823f32,0,0,1)
      hull.scale.set(1.63,1,.6)
      motion.push(t=>{boat.position.x=hull.position.x=2*Math.sin(.28*t);boat.position.y=(hull.position.y=-.23+.14*Math.sin(t*1.6))+.29; boat.rotation.z=hull.rotation.z=.06*Math.sin(t)})
    }
    if(kind==='sky') {
      const puff = new T.IcosahedronGeometry(1,1)
      const white = new T.MeshStandardMaterial({color:0xfff6ea,flatShading:true})
      for(let i=0;i<4;i++){
        const cloud = new T.Group()
        const base = i*6-9+random()*.9
        cloud.position.set(base,3+random()*1.8,-random()*4)
        for(let j=0;j<5;j++){
          const part = new T.Mesh(puff,white)
          part.position.set((j-2)*.61,random()*.16,random()*.25)
          part.scale.set(.84,.30+(2-Math.abs(j-2))*.21+random()*.17,.65)
          cloud.add(part)
        }
        group.add(cloud)
        motion.push(t=>cloud.position.x=base+1.6*Math.sin(.2*t+i))
      }
    }
    scene.fog=new T.FogExp2(tint,.054)
  }
  if(kind!=='light'){
    const points=[]
    for(let i=0;i<210;i++) points.push(random()*28-14,random()*10-2,random()*12-8)
    const dust=new T.Points(new T.BufferGeometry().setAttribute('position',new T.Float32BufferAttribute(points,3)),new T.PointsMaterial({color:0xfff2bf,size:.035}))
    scene.add(dust)
    motion.push(t=>{dust.rotation.y=t*.04;dust.position.y=.35*Math.sin(t*.7)})
  }
  const resize = new ResizeObserver(size)
  function size(){
    const w=panel.clientWidth,h=panel.clientHeight
    if (!w || !h) return
    renderer.setPixelRatio(Math.min(devicePixelRatio,1.5,960/Math.max(1,w)))
    renderer.setSize(w,h,false)
    const narrow=w<850
    const galaxy=kind==='stars'||kind==='spark'
    // Shift the projection, not the canvas, to keep the horizon behind the actions.
    const x=galaxy ? (narrow ? .76 : .74) : kind==='sail' ? .74 : .5
    const stacked = narrow && document.body.matches('.L-corporate,.L-monolith')
    const y=stacked ? .51 : galaxy ? (narrow ? .82 : .61) : (narrow ? .83 : .68)
    camera.setViewOffset(w,h,w*(.5-x),h*(.5-y),w,h)
    camera.fov=galaxy ? (narrow?68:48) : 50
    camera.updateProjectionMatrix()
  }
  size()
  resize.observe(panel)
  let pointer=0
  const point=e=>{
    if(e.pointerType!=='mouse') return
    const box=panel.getBoundingClientRect()
    pointer=(e.clientX-box.left)/box.width-.5
  }
  const leave=()=>{pointer=0}
  hero.addEventListener('pointermove',point)
  hero.addEventListener('pointerleave',leave)
  panel.prepend(canvas)
  canvas.addEventListener('webglcontextlost',()=>{
    canvas.remove()
    panel.dispatchEvent(new Event('scene-lost'))
  },{once:true})
  return [t=>{
    group.rotation.y+=((Math.sin(t*.24)*.08+pointer*.24)-group.rotation.y)*.055
    motion.forEach(f=>f(t))
    renderer.render(scene,camera)
  },()=>{
    hero.removeEventListener('pointermove',point)
    hero.removeEventListener('pointerleave',leave)
    resize.disconnect()
    scene.traverse(o=>{o.geometry?.dispose();o.material?.dispose()})
    renderer.dispose()
    canvas.remove()
  }]
}
