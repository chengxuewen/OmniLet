// D68/D71 Canvas 2D subset facade (Native). Records DisplayList v6 canvas ops.
(function () {
  'use strict';
  var contexts = {};
  var SUPPORTED = {
    save: 1, restore: 1, beginPath: 1, closePath: 1, moveTo: 1, lineTo: 1, rect: 1, roundRect: 1,
    arc: 1, arcTo: 1, ellipse: 1, bezierCurveTo: 1, quadraticCurveTo: 1, fill: 1, fillRect: 1,
    stroke: 1, strokeRect: 1, clip: 1, clearRect: 1, setLineDash: 1, getLineDash: 1,
    translate: 1, rotate: 1, scale: 1, transform: 1, setTransform: 1, resetTransform: 1,
    createLinearGradient: 1, createRadialGradient: 1, fillText: 1, strokeText: 1, measureText: 1
  };
  function fail(msg) { throw new Error('CanvasSubsetError: ' + msg); }
  function parseColor(v) {
    if (typeof v !== 'string') fail('color must be string');
    var s = v.trim();
    var m = /^#([0-9a-fA-F]{3,8})$/.exec(s);
    if (m) {
      var h = m[1];
      if (h.length === 3 || h.length === 4) {
        var r = parseInt(h[0] + h[0], 16), g = parseInt(h[1] + h[1], 16), b = parseInt(h[2] + h[2], 16);
        var a = h.length === 4 ? parseInt(h[3] + h[3], 16) : 255;
        return { r: r, g: g, b: b, a: a };
      }
      if (h.length === 6 || h.length === 8) {
        return { r: parseInt(h.slice(0,2),16), g: parseInt(h.slice(2,4),16), b: parseInt(h.slice(4,6),16), a: h.length === 8 ? parseInt(h.slice(6,8),16) : 255 };
      }
    }
    m = /^rgba?\(\s*([0-9]+)\s*,\s*([0-9]+)\s*,\s*([0-9]+)(?:\s*,\s*([0-9.]+))?\s*\)$/.exec(s);
    if (m) {
      var a2 = m[4] === undefined ? 255 : Math.round(Math.max(0, Math.min(1, parseFloat(m[4]))) * 255);
      return { r: Math.max(0, Math.min(255, parseInt(m[1],10))), g: Math.max(0, Math.min(255, parseInt(m[2],10))), b: Math.max(0, Math.min(255, parseInt(m[3],10))), a: a2 };
    }
    fail('unsupported color ' + s);
  }
  function parseFont(str) {
    var s = String(str).trim();
    var m = /^(?:(normal|bold)?\s*)?(\d+(?:\.\d+)?)px\s+(.+)$/.exec(s);
    if (!m) fail('unsupported font ' + s);
    var weight = m[1] === 'bold' ? 700 : 400;
    var size = parseFloat(m[2]);
    if (!(size > 0)) fail('invalid font size');
    var family = m[3].replace(/^"|"$/g, '');
    if (family !== 'OmniLet Sans' && family !== 'default' && family !== 'default-bold') fail('unsupported font family ' + family);
    return { font: weight === 700 || family === 'default-bold' ? 'default-bold' : 'default', size: size };
  }
  function parseSpacing(v) {
    var m = /^(-?\d+(?:\.\d+)?)px$/.exec(String(v).trim());
    if (!m) fail('unsupported letterSpacing ' + v);
    return parseFloat(m[1]);
  }
  function makeGradient(kind, args) {
    var g = { __gradient: true, kind: kind, args: args, stops: [] };
    g.addColorStop = function (offset, color) {
      var o = Number(offset);
      if (!isFinite(o) || o < 0 || o > 1) fail('invalid gradient stop offset');
      g.stops.push({ offset: o, color: parseColor(color) });
    };
    return g;
  }
  function toPaint(v, ctxObj) {
    if (v && v.__gradient) {
      var stops = v.stops.slice();
      stops.sort(function (a, b) { return a.offset - b.offset; });
      if (stops.length < 2) fail('gradient needs at least 2 stops');
      var a = v.args;
      if (v.kind === 'linear') return { kind: 'linear', x0: a[0], y0: a[1], x1: a[2], y1: a[3], stops: stops };
      return { kind: 'radial', x0: a[0], y0: a[1], r0: a[2], x1: a[3], y1: a[4], r1: a[5], stops: stops };
    }
    return { kind: 'solid', color: parseColor(v) };
  }
  function newState() {
    return { fillStyle: '#000000', strokeStyle: '#000000', lineWidth: 1, lineCap: 'butt', lineJoin: 'miter', miterLimit: 10, lineDash: [], lineDashOffset: 0, font: '16px OmniLet Sans', letterSpacing: 0, textAlign: 'left', textBaseline: 'alphabetic', matrix: [1,0,0,1,0,0] };
  }
  function matMul(m, a, b, c, d, e, f) {
    return [m[0]*a + m[2]*b, m[1]*a + m[3]*b, m[0]*c + m[2]*d, m[1]*c + m[3]*d, m[0]*e + m[2]*f + m[4], m[1]*e + m[3]*f + m[5]];
  }
  function createContext() {
    var state = newState();
    var stack = [];
    var path = [];
    var commands = [];
    function emit(op) { commands.push(op); }
    function addMove(x, y) { path.push({ k: 'move', x: x, y: y }); }
    function addLine(x, y) { path.push({ k: 'line', x: x, y: y }); }
    function addCubic(c1x, c1y, c2x, c2y, x, y) { path.push({ k: 'cubic', c1x: c1x, c1y: c1y, c2x: c2x, c2y: c2y, x: x, y: y }); }
    function addArc(cx, cy, r, a0, a1, ccw) {
      var delta = a1 - a0;
      if (ccw) { while (delta > 0) delta -= Math.PI * 2; while (delta < -Math.PI * 2) delta += Math.PI * 2; }
      else { while (delta < 0) delta += Math.PI * 2; while (delta > Math.PI * 2) delta -= Math.PI * 2; }
      if (Math.abs(delta) < 1e-9) return;
      var segs = Math.max(1, Math.ceil(Math.abs(delta) / (Math.PI / 2)));
      var step = delta / segs;
      var k = (4 / 3) * Math.tan(step / 4);
      for (var i = 0; i < segs; i++) {
        var s0 = a0 + step * i, s1 = s0 + step;
        var c0 = Math.cos(s0), s0n = Math.sin(s0), c1 = Math.cos(s1), s1n = Math.sin(s1);
        addCubic(cx + r*(c0 - k*s0n), cy + r*(s0n + k*c0), cx + r*(c1 + k*s1n), cy + r*(s1n - k*c1), cx + r*c1, cy + r*s1n);
      }
    }
    function ensureSubpath() { if (path.length === 0) addMove(0, 0); }
    function transformOp(m) { emit({ op: 'setTransform', a: m[0], b: m[1], c: m[2], d: m[3], e: m[4], f: m[5] }); }
    function alignCode(v) {
      var map = { left: 0, right: 1, center: 2, start: 3, end: 4 };
      if (!(v in map)) fail('unsupported textAlign ' + v);
      return map[v];
    }
    function baselineCode(v) {
      var map = { alphabetic: 0, top: 1, middle: 2, bottom: 3, ideographic: 4, hanging: 5 };
      if (!(v in map)) fail('unsupported textBaseline ' + v);
      return map[v];
    }
    var target = {
      __commands: commands,
      get fillStyle() { return state.fillStyle; }, set fillStyle(v) { if (typeof v === 'string') parseColor(v); else if (!v || !v.__gradient) fail('invalid fillStyle'); state.fillStyle = v; },
      get strokeStyle() { return state.strokeStyle; }, set strokeStyle(v) { if (typeof v === 'string') parseColor(v); else if (!v || !v.__gradient) fail('invalid strokeStyle'); state.strokeStyle = v; },
      get lineWidth() { return state.lineWidth; }, set lineWidth(v) { if (!(Number(v) > 0)) fail('invalid lineWidth'); state.lineWidth = Number(v); },
      get lineCap() { return state.lineCap; }, set lineCap(v) { if (['butt','round','square'].indexOf(v) < 0) fail('invalid lineCap'); state.lineCap = v; },
      get lineJoin() { return state.lineJoin; }, set lineJoin(v) { if (['miter','round','bevel'].indexOf(v) < 0) fail('invalid lineJoin'); state.lineJoin = v; },
      get miterLimit() { return state.miterLimit; }, set miterLimit(v) { if (!(Number(v) >= 1)) fail('invalid miterLimit'); state.miterLimit = Number(v); },
      get lineDashOffset() { return state.lineDashOffset; }, set lineDashOffset(v) { state.lineDashOffset = Number(v); },
      get font() { return state.font; }, set font(v) { parseFont(v); state.font = String(v); },
      get letterSpacing() { return state.letterSpacing + 'px'; }, set letterSpacing(v) { state.letterSpacing = parseSpacing(v); },
      get textAlign() { return state.textAlign; }, set textAlign(v) { alignCode(v); state.textAlign = v; },
      get textBaseline() { return state.textBaseline; }, set textBaseline(v) { baselineCode(v); state.textBaseline = v; },
      save: function () { stack.push(JSON.parse(JSON.stringify(state))); emit({ op: 'pushState' }); },
      restore: function () { if (stack.length > 0) state = stack.pop(); emit({ op: 'popState' }); },
      beginPath: function () { path = []; },
      closePath: function () { path.push({ k: 'close' }); },
      moveTo: function (x, y) { addMove(Number(x), Number(y)); },
      lineTo: function (x, y) { ensureSubpath(); addLine(Number(x), Number(y)); },
      rect: function (x, y, w, h) { addMove(x, y); addLine(x+w, y); addLine(x+w, y+h); addLine(x, y+h); path.push({k:'close'}); },
      roundRect: function (x, y, w, h, r) { var rr = Array.isArray(r) ? r[0] : (r === undefined ? 0 : r); addMove(x+rr, y); addLine(x+w-rr, y); addCubic(x+w-rr/2, y, x+w, y+rr/2, x+w, y+rr); addLine(x+w, y+h-rr); addCubic(x+w, y+h-rr/2, x+w-rr/2, y+h, x+w-rr, y+h); addLine(x+rr, y+h); addCubic(x+rr/2, y+h, x, y+h-rr/2, x, y+h-rr); addLine(x, y+rr); addCubic(x, y+rr/2, x+rr/2, y, x+rr, y); path.push({k:'close'}); },
      arc: function (cx, cy, r, a0, a1, ccw) { var sx = cx + r*Math.cos(a0), sy = cy + r*Math.sin(a0); if (path.length === 0) addMove(sx, sy); else addLine(sx, sy); addArc(cx, cy, r, a0, a1, !!ccw); },
      arcTo: function (x1, y1, x2, y2, r) { ensureSubpath(); var last = path[path.length-1]; if (!last || last.k === 'close') { addMove(x1,y1); return; } addLine(x1, y1); if (r > 0) addLine(x2, y2); },
      ellipse: function (cx, cy, rx, ry, rot, a0, a1, ccw) { var cr = Math.cos(rot || 0), sr = Math.sin(rot || 0); function ep(ux, uy) { return [cx + ux*cr - uy*sr, cy + ux*sr + uy*cr]; } var start = ep(rx*Math.cos(a0), ry*Math.sin(a0)); if (path.length === 0) addMove(start[0], start[1]); else addLine(start[0], start[1]); var segs = Math.max(1, Math.ceil(Math.abs(a1 - a0) / (Math.PI / 2))); var step = (a1 - a0) / segs; var k = (4/3)*Math.tan(step/4); for (var i=0;i<segs;i++){ var s0=a0+step*i, s1=s0+step; var c0=Math.cos(s0),s0n=Math.sin(s0),c1=Math.cos(s1),s1n=Math.sin(s1); var p1=ep(rx*(c0-k*s0n), ry*(s0n+k*c0)); var p2=ep(rx*(c1+k*s1n), ry*(s1n-k*c1)); var p3=ep(rx*c1, ry*s1n); addCubic(p1[0],p1[1],p2[0],p2[1],p3[0],p3[1]); } },
      bezierCurveTo: function (c1x,c1y,c2x,c2y,x,y) { ensureSubpath(); addCubic(c1x,c1y,c2x,c2y,x,y); },
      quadraticCurveTo: function (cx,cy,x,y) { ensureSubpath(); path.push({k:'quad', cx:cx, cy:cy, x:x, y:y}); },
      fill: function (rule) { if (path.length === 0) return; emit({ op: 'fillPath', rule: rule === 'evenodd' ? 1 : 0, paint: toPaint(state.fillStyle), path: path.slice() }); },
      fillRect: function (x,y,w,h) { emit({ op: 'fillPath', rule: 0, paint: toPaint(state.fillStyle), path: [{k:'move',x:x,y:y},{k:'line',x:x+w,y:y},{k:'line',x:x+w,y:y+h},{k:'line',x:x,y:y+h},{k:'close'}] }); },
      stroke: function () { if (path.length === 0) return; var cap = {butt:0,round:1,square:2}[state.lineCap]; var join = {miter:0,round:1,bevel:2}[state.lineJoin]; emit({ op:'strokePath', paint:toPaint(state.strokeStyle), width:state.lineWidth, cap:cap, join:join, miterLimit:state.miterLimit, dash:state.lineDash.slice(), dashOffset:state.lineDashOffset, path:path.slice() }); },
      strokeRect: function (x,y,w,h) { var old = path; path = [{k:'move',x:x,y:y},{k:'line',x:x+w,y:y},{k:'line',x:x+w,y:y+h},{k:'line',x:x,y:y+h},{k:'close'}]; this.stroke(); path = old; },
      clip: function (rule) { if (path.length === 0) return; emit({ op:'clipPath', rule: rule === 'evenodd' ? 1 : 0, path: path.slice() }); },
      clearRect: function (x,y,w,h) { emit({ op:'clearRect', rect:{x:x,y:y,width:w,height:h} }); },
      setLineDash: function (arr) { state.lineDash = Array.prototype.slice.call(arr).map(Number); },
      getLineDash: function () { return state.lineDash.slice(); },
      translate: function (x,y) { state.matrix = matMul(state.matrix, 1,0,0,1,x,y); transformOp(state.matrix); },
      scale: function (x,y) { state.matrix = matMul(state.matrix, x,0,0,y,0,0); transformOp(state.matrix); },
      rotate: function (a) { var c=Math.cos(a), s=Math.sin(a); state.matrix = matMul(state.matrix, c,s,-s,c,0,0); transformOp(state.matrix); },
      transform: function (a,b,c,d,e,f) { state.matrix = matMul(state.matrix,a,b,c,d,e,f); transformOp(state.matrix); },
      setTransform: function (a,b,c,d,e,f) { state.matrix = [a,b,c,d,e,f]; transformOp(state.matrix); },
      resetTransform: function () { state.matrix = [1,0,0,1,0,0]; transformOp(state.matrix); },
      createLinearGradient: function (x0,y0,x1,y1) { return makeGradient('linear', [x0,y0,x1,y1]); },
      createRadialGradient: function (x0,y0,r0,x1,y1,r1) { return makeGradient('radial', [x0,y0,r0,x1,y1,r1]); },
      measureText: function (text) {
        var f = parseFont(state.font);
        var raw = typeof globalThis.__omniletMeasureText === 'function' ? globalThis.__omniletMeasureText(f.font, String(text), f.size, state.letterSpacing) : 'null';
        var m = JSON.parse(raw);
        if (!m) fail('text metrics unavailable');
        return { width: m.width, actualBoundingBoxAscent: m.ascent, actualBoundingBoxDescent: m.descent };
      },
      fillText: function (text,x,y) { var f=parseFont(state.font); emit({ op:'fillText', x:x, y:y, paint:toPaint(state.fillStyle), fontSize:f.size, font:f.font, align:alignCode(state.textAlign), baseline:baselineCode(state.textBaseline), letterSpacing:state.letterSpacing, text:String(text) }); },
      strokeText: function (text,x,y) { var f=parseFont(state.font); emit({ op:'strokeText', x:x, y:y, paint:toPaint(state.strokeStyle), fontSize:f.size, font:f.font, align:alignCode(state.textAlign), baseline:baselineCode(state.textBaseline), letterSpacing:state.letterSpacing, strokeWidth:state.lineWidth, text:String(text) }); }
    };
    return new Proxy(target, {
      get: function (obj, prop) {
        if (typeof prop === 'symbol') return obj[prop];
        if (prop in obj) return obj[prop];
        if (prop === '__state') return state;
        return undefined;
      },
      set: function (obj, prop, value) {
        if (typeof prop === 'symbol') return Reflect.set(obj, prop, value);
        if (prop in obj) { obj[prop] = value; return true; }
        fail('unsupported Canvas 2D property: ' + String(prop));
      }
    });
  }
  globalThis.__omniletCanvasFor = function (uid, handler, width, height) {
    var w = Math.round(Number(width)), h = Math.round(Number(height));
    var entry = contexts[uid];
    if (!entry || entry.width !== w || entry.height !== h) {
      var ctx = createContext();
      entry = { width: w, height: h, ctx: ctx };
      contexts[uid] = entry;
      var page = globalThis.__omniletGetPage ? globalThis.__omniletGetPage() : null;
      if (page && page.methods && typeof page.methods[handler] === 'function') {
        page.methods[handler].call(page.methods, { ctx: ctx, width: w, height: h });
      }
    }
    return { commands: entry.ctx.__commands.slice() };
  };
})();

(function () {
  'use strict';
  var nextId = 1;
  var callbacks = {};
  globalThis.requestAnimationFrame = function (cb) {
    if (typeof cb !== 'function') throw new Error('requestAnimationFrame expects function');
    var id = nextId++;
    callbacks[id] = cb;
    return id;
  };
  globalThis.cancelAnimationFrame = function (id) {
    delete callbacks[id];
  };
  globalThis.__omniletHasAnimation = function () {
    return Object.keys(callbacks).length > 0;
  };
  globalThis.__omniletAnimationTick = function (timestampMs) {
    var ids = Object.keys(callbacks);
    if (ids.length === 0) return false;
    var batch = [];
    for (var i = 0; i < ids.length; i++) {
      var cb = callbacks[ids[i]];
      delete callbacks[ids[i]];
      if (typeof cb === 'function') batch.push(cb);
    }
    for (var j = 0; j < batch.length; j++) batch[j](Number(timestampMs));
    return true;
  };
})();
