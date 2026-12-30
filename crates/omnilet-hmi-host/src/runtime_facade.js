// Track H D5 minimal HMI runtime facade (embedded in omnilet-hmi-host).
// Implements the D5 subset of reactive/ref/computed/watch/createPage with no DOM/BOM.
(function () {
  'use strict';

  var dirtyPaths = [];
  var proxyToRaw = new WeakMap();
  var depMap = new WeakMap();
  var refToPaths = new WeakMap();
  var computedEntries = [];
  var watchers = [];
  var page = null;
  var currentComputed = null;

  function isObject(v) {
    return v !== null && (typeof v === 'object' || typeof v === 'function');
  }

  function isPlainObject(v) {
    return isObject(v) && Object.prototype.toString.call(v) === '[object Object]';
  }

  function isArray(v) {
    return Array.isArray(v);
  }

  function isRef(v) {
    return isObject(v) && v.__v_isRef === true;
  }

  function isComputed(v) {
    return isObject(v) && v.__v_isComputed === true;
  }

  function rawOf(v) {
    if (isObject(v) && proxyToRaw.has(v)) return proxyToRaw.get(v);
    return v;
  }

  function escapeToken(token) {
    return String(token).replace(/~/g, '~0').replace(/\//g, '~1');
  }

  function childPath(parent, key) {
    return parent + '/' + escapeToken(key);
  }

  function recordDirty(path) {
    for (var i = 0; i < dirtyPaths.length; i++) {
      if (dirtyPaths[i] === path) {
        dirtyPaths.splice(i, 1);
        break;
      }
    }
    dirtyPaths.push(path);
  }

  function registerRefPath(refObj, path) {
    var set = refToPaths.get(refObj);
    if (!set) {
      set = new Set();
      refToPaths.set(refObj, set);
    }
    set.add(path);
  }

  function registerRefs(value, path, seen) {
    if (!isObject(value) || isRef(value)) return;
    var raw = rawOf(value);
    if (!isArray(raw) && !isPlainObject(raw)) return;
    if (seen.has(raw)) return;
    seen.add(raw);
    if (isArray(raw)) {
      for (var i = 0; i < raw.length; i++) {
        var item = raw[i];
        var itemPath = childPath(path, i);
        if (isRef(item)) registerRefPath(item, itemPath);
        else registerRefs(item, itemPath, seen);
      }
      return;
    }
    var keys = Object.keys(raw);
    for (var k = 0; k < keys.length; k++) {
      var key = keys[k];
      var child = raw[key];
      var p = childPath(path, key);
      if (isRef(child)) registerRefPath(child, p);
      else registerRefs(child, p, seen);
    }
  }

  function markRefPathsDirty(refObj) {
    var set = refToPaths.get(refObj);
    if (!set) return;
    set.forEach(function (p) { recordDirty(p); });
  }

  function invalidateEntry(entry) {
    if (entry.dirty) return;
    entry.dirty = true;
    markRefPathsDirty(entry.ref);
    invalidateTarget(entry.ref);
  }

  function invalidateEntries(set) {
    if (!set) return;
    var copy = [];
    set.forEach(function (entry) { copy.push(entry); });
    for (var i = 0; i < copy.length; i++) invalidateEntry(copy[i]);
  }

  function invalidateTarget(target) {
    var byKey = depMap.get(target);
    if (!byKey) return;
    byKey.forEach(function (set) { invalidateEntries(set); });
  }

  function invalidateKey(target, key) {
    var byKey = depMap.get(target);
    if (!byKey) return;
    invalidateEntries(byKey.get(String(key)));
  }

  function trackDep(target, key) {
    if (!currentComputed) return;
    var byKey = depMap.get(target);
    if (!byKey) {
      byKey = new Map();
      depMap.set(target, byKey);
    }
    var k = String(key);
    var set = byKey.get(k);
    if (!set) {
      set = new Set();
      byKey.set(k, set);
    }
    set.add(currentComputed);
  }

  var ARRAY_MUTATORS = ['push', 'pop', 'shift', 'unshift', 'splice', 'sort', 'reverse', 'fill', 'copyWithin'];

  function createHandler(path) {
    return {
      get: function (target, key, receiver) {
        if (typeof key === 'symbol') return Reflect.get(target, key, receiver);
        if (isArray(target) && ARRAY_MUTATORS.indexOf(key) >= 0) {
          return function () {
            var args = [];
            for (var i = 0; i < arguments.length; i++) args.push(rawOf(arguments[i]));
            var result = Array.prototype[key].apply(target, args);
            recordDirty(path);
            invalidateTarget(target);
            return result;
          };
        }
        trackDep(target, key);
        var value = Reflect.get(target, key, receiver);
        if (isRef(value)) {
          return value.value;
        }
        if (isObject(value)) {
          if (isArray(value) || isPlainObject(value)) return wrap(value, childPath(path, key));
        }
        return value;
      },
      set: function (target, key, value) {
        if (typeof key === 'symbol') return Reflect.set(target, key, value);
        var existing = target[key];
        var p = childPath(path, key);
        if (isRef(existing) && !isRef(value)) {
          existing.value = value;
          recordDirty(p);
          return true;
        }
        var stored = rawOf(value);
        if (isRef(stored)) registerRefPath(stored, p);
        else registerRefs(stored, p, new WeakSet());
        target[key] = stored;
        recordDirty(p);
        if (isArray(target)) invalidateTarget(target);
        else invalidateKey(target, key);
        return true;
      },
      deleteProperty: function (target, key) {
        var ok = Reflect.deleteProperty(target, key);
        if (ok) {
          recordDirty(childPath(path, key));
          if (isArray(target)) invalidateTarget(target);
          else invalidateKey(target, key);
        }
        return ok;
      },
    };
  }

  function wrap(value, path) {
    if (!isObject(value)) return value;
    if (isRef(value)) return value.value;
    if (proxyToRaw.has(value)) return value;
    var raw = rawOf(value);
    if (!isArray(raw) && !isPlainObject(raw)) return raw;
    var proxy = new Proxy(raw, createHandler(path));
    proxyToRaw.set(proxy, raw);
    return proxy;
  }

  function reactive(target) {
    if (arguments.length !== 1) throw new Error('reactive expects exactly one argument');
    if (!isArray(target) && !isPlainObject(target)) {
      throw new Error('reactive target must be a plain object or array');
    }
    if (proxyToRaw.has(target)) return target;
    return wrap(target, '');
  }

  function ref(value) {
    if (arguments.length !== 1) throw new Error('ref expects exactly one argument');
    var r = { __v_isRef: true, __rawValue: value };
    Object.defineProperty(r, 'value', {
      get: function () {
        trackDep(r, 'value');
        return r.__rawValue;
      },
      set: function (v) {
        if (isRef(v)) v = v.value;
        if (Object.is(r.__rawValue, v)) return;
        r.__rawValue = v;
        markRefPathsDirty(r);
        invalidateTarget(r);
      },
      enumerable: true,
      configurable: false,
    });
    return r;
  }

  function computed(getter) {
    if (arguments.length !== 1) throw new Error('computed expects exactly one getter argument');
    if (typeof getter !== 'function') throw new Error('computed requires a getter function');
    var entry = { dirty: true, has: false, value: undefined, getter: getter, ref: null };
    var r = { __v_isRef: true, __v_isComputed: true };
    entry.ref = r;
    computedEntries.push(entry);
    Object.defineProperty(r, 'value', {
      get: function () {
        if (!entry.has || entry.dirty) {
          var prev = currentComputed;
          currentComputed = entry;
          try {
            entry.value = getter();
            entry.has = true;
            entry.dirty = false;
          } finally {
            currentComputed = prev;
          }
        }
        trackDep(r, 'value');
        return entry.value;
      },
      set: function () {
        throw new Error('computed is read-only');
      },
      enumerable: true,
      configurable: false,
    });
    return r;
  }

  function watch(source, cb) {
    if (arguments.length !== 2) {
      throw new Error('watch expects exactly source and callback arguments');
    }
    if (typeof source !== 'function') throw new Error('watch source must be a function');
    if (typeof cb !== 'function') throw new Error('watch callback must be a function');
    var entry = { source: source, cb: cb, oldValue: source(), active: true };
    watchers.push(entry);
    return function () {
      entry.active = false;
      for (var i = 0; i < watchers.length; i++) {
        if (watchers[i] === entry) {
          watchers.splice(i, 1);
          break;
        }
      }
    };
  }

  function flushWatches() {
    var list = watchers.slice();
    for (var i = 0; i < list.length; i++) {
      var w = list[i];
      if (!w.active) continue;
      var nv = w.source();
      if (!Object.is(nv, w.oldValue)) {
        var ov = w.oldValue;
        w.oldValue = nv;
        w.cb(nv, ov);
      }
    }
  }

  function createPage(config) {
    if (arguments.length !== 1) throw new Error('createPage expects exactly one config object');
    if (!isObject(config)) throw new Error('createPage config must be an object');
    if (page !== null) throw new Error('createPage may only be called once');
    var state = config.state;
    if (!isArray(state) && !isPlainObject(state)) {
      throw new Error('createPage requires a reactive state object');
    }
    var methods = config.methods === undefined ? {} : config.methods;
    if (!isObject(methods) || isArray(methods)) throw new Error('createPage methods must be an object');
    var methodKeys = Object.keys(methods);
    for (var i = 0; i < methodKeys.length; i++) {
      if (typeof methods[methodKeys[i]] !== 'function') {
        throw new Error('createPage method must be a function: ' + methodKeys[i]);
      }
    }
    var onLoad = config.onLoad;
    var onUnload = config.onUnload;
    if (onLoad !== undefined && typeof onLoad !== 'function') throw new Error('onLoad must be a function');
    if (onUnload !== undefined && typeof onUnload !== 'function') throw new Error('onUnload must be a function');
    var stateRaw = rawOf(state);
    page = {
      state: state,
      stateRaw: stateRaw,
      methods: methods,
      onLoad: onLoad,
      onUnload: onUnload,
      loaded: false,
    };
    registerRefs(stateRaw, '', new WeakSet());
  }

  function snapshot(value) {
    if (isRef(value)) return snapshot(value.value);
    if (isArray(value)) {
      var arr = [];
      for (var i = 0; i < value.length; i++) arr.push(snapshot(value[i]));
      return arr;
    }
    if (isPlainObject(value)) {
      var out = {};
      var keys = Object.keys(value);
      for (var k = 0; k < keys.length; k++) out[keys[k]] = snapshot(value[keys[k]]);
      return out;
    }
    return value;
  }

  function stateJson() {
    if (page === null) throw new Error('createPage was not called');
    return JSON.stringify(snapshot(page.stateRaw));
  }

  function takeDirtyJson() {
    var out = JSON.stringify(dirtyPaths);
    dirtyPaths = [];
    return out;
  }

  function restoreInto(raw, snap) {
    if (isArray(raw) && isArray(snap)) {
      raw.length = 0;
      for (var i = 0; i < snap.length; i++) raw.push(snap[i]);
      return;
    }
    if (isPlainObject(raw) && isPlainObject(snap)) {
      var existingKeys = Object.keys(raw);
      for (var e = 0; e < existingKeys.length; e++) {
        if (!Object.prototype.hasOwnProperty.call(snap, existingKeys[e])) delete raw[existingKeys[e]];
      }
      var keys = Object.keys(snap);
      for (var k = 0; k < keys.length; k++) {
        var key = keys[k];
        var cur = raw[key];
        var next = snap[key];
        if (isRef(cur)) {
          if (!isComputed(cur)) cur.__rawValue = next;
          continue;
        }
        if ((isArray(cur) && isArray(next)) || (isPlainObject(cur) && isPlainObject(next))) {
          restoreInto(cur, next);
          continue;
        }
        raw[key] = next;
      }
      return;
    }
  }

  function restoreStateJson(json) {
    if (page === null) throw new Error('createPage was not called');
    var snap = JSON.parse(json);
    if (!isArray(snap) && !isPlainObject(snap)) {
      throw new Error('state snapshot must be an object');
    }
    dirtyPaths = [];
    currentComputed = null;
    restoreInto(page.stateRaw, snap);
    for (var i = 0; i < computedEntries.length; i++) computedEntries[i].dirty = true;
    dirtyPaths = [];
  }

  function invoke(name, eventJson) {
    if (arguments.length !== 1 && arguments.length !== 2) {
      throw new Error('__omniletInvoke expects one method name and optional event JSON');
    }
    if (page === null) throw new Error('createPage was not called');
    if (typeof name !== 'string' || !/^[A-Za-z_$][\w$]*$/.test(name)) {
      throw new Error('unknown method: ' + String(name));
    }
    var method = page.methods[name];
    if (typeof method !== 'function') throw new Error('unknown method: ' + name);
    var result;
    if (arguments.length === 2) {
      if (typeof eventJson !== 'string') throw new Error('event payload must be a JSON string');
      var event;
      try {
        event = JSON.parse(eventJson);
      } catch (err) {
        throw new Error('invalid event JSON');
      }
      if (!isPlainObject(event)) throw new Error('event payload must be a plain object');
      result = method.call(page.methods, event);
    } else {
      result = method.call(page.methods);
    }
    flushWatches();
    if (result === undefined) return 'null';
    var text = JSON.stringify(result);
    return typeof text === 'string' ? text : 'null';
  }

  function hasMethod(name) {
    if (page === null) return false;
    if (typeof name !== 'string' || !/^[A-Za-z_$][\w$]*$/.test(name)) return false;
    return typeof page.methods[name] === 'function';
  }

  function load() {
    if (page === null) throw new Error('createPage was not called');
    if (page.loaded) return;
    page.loaded = true;
    if (page.onLoad) page.onLoad();
    flushWatches();
  }

  function getPerfMetrics() {
    if (globalThis.__omniletPerfMetrics) return JSON.parse(globalThis.__omniletPerfMetrics);
    return { mode: 'native', backend: 'hmi-cpu-skia', width: 0, height: 0, dpr: 1, active: false, frames: 0, fps: null, frameMsP50: null, frameMsP95: null, workMsP50: null, workMsP95: null, renderMsP50: null, renderMsP95: null, rasterMsP50: null, rasterMsP95: null };
  }
  function resetPerfMetrics() {
    globalThis.__omniletPerfResetPending = true;
  }
  var facade = {
    reactive: reactive,
    ref: ref,
    computed: computed,
    watch: watch,
    createPage: createPage,
    getPerfMetrics: getPerfMetrics,
    resetPerfMetrics: resetPerfMetrics,
  };

  globalThis.__omniletHmiFacade = facade;
  globalThis.require = function (id) {
    if (id === 'omnilet-hmi-runtime.js') return facade;
    throw new Error('module not available in HMI runtime: ' + String(id));
  };
  globalThis.__omniletStateJson = stateJson;
  globalThis.__omniletTakeDirtyJson = takeDirtyJson;
  globalThis.__omniletRestoreState = restoreStateJson;
  globalThis.__omniletHasMethod = hasMethod;
  globalThis.__omniletInvoke = invoke;
  globalThis.__omniletGetPage = function () { return page; };
  globalThis.__omniletTakePerfReset = function () {
    var pending = globalThis.__omniletPerfResetPending === true;
    globalThis.__omniletPerfResetPending = false;
    return pending;
  };
  globalThis.__omniletLoad = load;
})();
