"use strict";
/*! omnilet-runtime 0.1.0-slice2 mode=dev target=web vendor=@vue/reactivity@3.5.44 */
"use strict";
var OmniletRuntime = (() => {
  var __defProp = Object.defineProperty;
  var __defProps = Object.defineProperties;
  var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
  var __getOwnPropDescs = Object.getOwnPropertyDescriptors;
  var __getOwnPropNames = Object.getOwnPropertyNames;
  var __getOwnPropSymbols = Object.getOwnPropertySymbols;
  var __hasOwnProp = Object.prototype.hasOwnProperty;
  var __propIsEnum = Object.prototype.propertyIsEnumerable;
  var __defNormalProp = (obj, key, value) => key in obj ? __defProp(obj, key, { enumerable: true, configurable: true, writable: true, value }) : obj[key] = value;
  var __spreadValues = (a, b) => {
    for (var prop in b || (b = {}))
      if (__hasOwnProp.call(b, prop))
        __defNormalProp(a, prop, b[prop]);
    if (__getOwnPropSymbols)
      for (var prop of __getOwnPropSymbols(b)) {
        if (__propIsEnum.call(b, prop))
          __defNormalProp(a, prop, b[prop]);
      }
    return a;
  };
  var __spreadProps = (a, b) => __defProps(a, __getOwnPropDescs(b));
  var __export = (target, all) => {
    for (var name in all)
      __defProp(target, name, { get: all[name], enumerable: true });
  };
  var __copyProps = (to, from, except, desc) => {
    if (from && typeof from === "object" || typeof from === "function") {
      for (let key of __getOwnPropNames(from))
        if (!__hasOwnProp.call(to, key) && key !== except)
          __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
    }
    return to;
  };
  var __toCommonJS = (mod) => __copyProps(__defProp({}, "__esModule", { value: true }), mod);
  var __publicField = (obj, key, value) => __defNormalProp(obj, typeof key !== "symbol" ? key + "" : key, value);

  // runtime/web/vendor-entry.ts
  var vendor_entry_exports = {};
  __export(vendor_entry_exports, {
    computed: () => computed,
    createApp: () => createApp,
    createPage: () => createPage2,
    getPerfMetrics: () => getPerfMetrics,
    reactive: () => reactive,
    ref: () => ref,
    resetPerfMetrics: () => resetPerfMetrics,
    storage: () => storage,
    watch: () => watch
  });

  // ../node_modules/.pnpm/@vue+shared@3.5.44/node_modules/@vue/shared/dist/shared.esm-bundler.js
  // @__NO_SIDE_EFFECTS__
  function makeMap(str) {
    const map = /* @__PURE__ */ Object.create(null);
    for (const key of str.split(",")) map[key] = 1;
    return (val) => val in map;
  }
  var EMPTY_OBJ = true ? Object.freeze({}) : {};
  var EMPTY_ARR = true ? Object.freeze([]) : [];
  var NOOP = () => {
  };
  var extend = Object.assign;
  var remove = (arr, el) => {
    const i = arr.indexOf(el);
    if (i > -1) {
      arr.splice(i, 1);
    }
  };
  var hasOwnProperty = Object.prototype.hasOwnProperty;
  var hasOwn = (val, key) => hasOwnProperty.call(val, key);
  var isArray = Array.isArray;
  var isMap = (val) => toTypeString(val) === "[object Map]";
  var isSet = (val) => toTypeString(val) === "[object Set]";
  var isFunction = (val) => typeof val === "function";
  var isString = (val) => typeof val === "string";
  var isSymbol = (val) => typeof val === "symbol";
  var isObject = (val) => val !== null && typeof val === "object";
  var objectToString = Object.prototype.toString;
  var toTypeString = (value) => objectToString.call(value);
  var toRawType = (value) => {
    return toTypeString(value).slice(8, -1);
  };
  var isPlainObject = (val) => toTypeString(val) === "[object Object]";
  var isIntegerKey = (key) => isString(key) && key !== "NaN" && key[0] !== "-" && "" + parseInt(key, 10) === key;
  var cacheStringFunction = (fn) => {
    const cache = /* @__PURE__ */ Object.create(null);
    return ((str) => {
      const hit = cache[str];
      return hit || (cache[str] = fn(str));
    });
  };
  var camelizeRE = /-\w/g;
  var camelize = cacheStringFunction(
    (str) => {
      return str.replace(camelizeRE, (c) => c.slice(1).toUpperCase());
    }
  );
  var hyphenateRE = /\B([A-Z])/g;
  var hyphenate = cacheStringFunction(
    (str) => str.replace(hyphenateRE, "-$1").toLowerCase()
  );
  var capitalize = cacheStringFunction((str) => {
    return str.charAt(0).toUpperCase() + str.slice(1);
  });
  var toHandlerKey = cacheStringFunction(
    (str) => {
      const s = str ? `on${capitalize(str)}` : ``;
      return s;
    }
  );
  var hasChanged = (value, oldValue) => !Object.is(value, oldValue);
  var specialBooleanAttrs = `itemscope,allowfullscreen,formnovalidate,ismap,nomodule,novalidate,playsinline,readonly`;
  var isBooleanAttr = /* @__PURE__ */ makeMap(
    specialBooleanAttrs + `,async,autofocus,autoplay,controls,default,defer,disabled,inert,loop,open,required,reversed,scoped,seamless,checked,muted,multiple,selected`
  );

  // ../node_modules/.pnpm/@vue+reactivity@3.5.44/node_modules/@vue/reactivity/dist/reactivity.esm-bundler.js
  function warn(msg, ...args) {
    console.warn(`[Vue warn] ${msg}`, ...args);
  }
  var activeEffectScope;
  function getCurrentScope() {
    return activeEffectScope;
  }
  var activeSub;
  var pausedQueueEffects = /* @__PURE__ */ new WeakSet();
  var ReactiveEffect = class {
    constructor(fn) {
      this.fn = fn;
      this.deps = void 0;
      this.depsTail = void 0;
      this.flags = 1 | 4;
      this.next = void 0;
      this.cleanup = void 0;
      this.scheduler = void 0;
      if (activeEffectScope) {
        if (activeEffectScope.active) {
          activeEffectScope.effects.push(this);
        } else {
          this.flags &= -2;
        }
      }
    }
    pause() {
      this.flags |= 64;
    }
    resume() {
      if (this.flags & 64) {
        this.flags &= -65;
        if (pausedQueueEffects.has(this)) {
          pausedQueueEffects.delete(this);
          this.trigger();
        }
      }
    }
    /**
     * @internal
     */
    notify() {
      if (this.flags & 2 && !(this.flags & 32)) {
        return;
      }
      if (!(this.flags & 8)) {
        batch(this);
      }
    }
    run() {
      if (!(this.flags & 1)) {
        return this.fn();
      }
      this.flags |= 2;
      cleanupEffect(this);
      prepareDeps(this);
      const prevEffect = activeSub;
      const prevShouldTrack = shouldTrack;
      activeSub = this;
      shouldTrack = true;
      try {
        return this.fn();
      } finally {
        if (activeSub !== this) {
          warn(
            "Active effect was not restored correctly - this is likely a Vue internal bug."
          );
        }
        cleanupDeps(this);
        activeSub = prevEffect;
        shouldTrack = prevShouldTrack;
        this.flags &= -3;
      }
    }
    stop() {
      if (this.flags & 1) {
        for (let link = this.deps; link; link = link.nextDep) {
          removeSub(link);
        }
        this.deps = this.depsTail = void 0;
        cleanupEffect(this);
        this.onStop && this.onStop();
        this.flags &= -2;
      }
    }
    trigger() {
      if (this.flags & 64) {
        pausedQueueEffects.add(this);
      } else if (this.scheduler) {
        this.scheduler();
      } else {
        this.runIfDirty();
      }
    }
    /**
     * @internal
     */
    runIfDirty() {
      if (isDirty(this)) {
        this.run();
      }
    }
    get dirty() {
      return isDirty(this);
    }
  };
  var batchDepth = 0;
  var batchedSub;
  var batchedComputed;
  function batch(sub, isComputed = false) {
    sub.flags |= 8;
    if (isComputed) {
      sub.next = batchedComputed;
      batchedComputed = sub;
      return;
    }
    sub.next = batchedSub;
    batchedSub = sub;
  }
  function startBatch() {
    batchDepth++;
  }
  function endBatch() {
    if (--batchDepth > 0) {
      return;
    }
    if (batchedComputed) {
      let e = batchedComputed;
      batchedComputed = void 0;
      while (e) {
        const next = e.next;
        e.next = void 0;
        e.flags &= -9;
        e = next;
      }
    }
    let error;
    while (batchedSub) {
      let e = batchedSub;
      batchedSub = void 0;
      while (e) {
        const next = e.next;
        e.next = void 0;
        e.flags &= -9;
        if (e.flags & 1) {
          try {
            ;
            e.trigger();
          } catch (err) {
            if (!error) error = err;
          }
        }
        e = next;
      }
    }
    if (error) throw error;
  }
  function prepareDeps(sub) {
    for (let link = sub.deps; link; link = link.nextDep) {
      link.version = -1;
      link.prevActiveLink = link.dep.activeLink;
      link.dep.activeLink = link;
    }
  }
  function cleanupDeps(sub) {
    let head;
    let tail = sub.depsTail;
    let link = tail;
    while (link) {
      const prev = link.prevDep;
      if (link.version === -1) {
        if (link === tail) tail = prev;
        removeSub(link);
        removeDep(link);
      } else {
        head = link;
      }
      link.dep.activeLink = link.prevActiveLink;
      link.prevActiveLink = void 0;
      link = prev;
    }
    sub.deps = head;
    sub.depsTail = tail;
  }
  function isDirty(sub) {
    for (let link = sub.deps; link; link = link.nextDep) {
      if (link.dep.version !== link.version || link.dep.computed && (refreshComputed(link.dep.computed) || link.dep.version !== link.version)) {
        return true;
      }
    }
    if (sub._dirty) {
      return true;
    }
    return false;
  }
  function refreshComputed(computed2) {
    if (computed2.flags & 4 && !(computed2.flags & 16)) {
      return;
    }
    computed2.flags &= -17;
    if (computed2.globalVersion === globalVersion) {
      return;
    }
    computed2.globalVersion = globalVersion;
    if (!computed2.isSSR && computed2.flags & 128 && (!computed2.deps && !computed2._dirty || !isDirty(computed2))) {
      return;
    }
    computed2.flags |= 2;
    const dep = computed2.dep;
    const prevSub = activeSub;
    const prevShouldTrack = shouldTrack;
    activeSub = computed2;
    shouldTrack = true;
    try {
      prepareDeps(computed2);
      const value = computed2.fn(computed2._value);
      if (dep.version === 0 || hasChanged(value, computed2._value)) {
        computed2.flags |= 128;
        computed2._value = value;
        dep.version++;
      }
    } catch (err) {
      dep.version++;
      throw err;
    } finally {
      activeSub = prevSub;
      shouldTrack = prevShouldTrack;
      cleanupDeps(computed2);
      computed2.flags &= -3;
    }
  }
  function removeSub(link, soft = false) {
    const { dep, prevSub, nextSub } = link;
    if (prevSub) {
      prevSub.nextSub = nextSub;
      link.prevSub = void 0;
    }
    if (nextSub) {
      nextSub.prevSub = prevSub;
      link.nextSub = void 0;
    }
    if (dep.subsHead === link) {
      dep.subsHead = nextSub;
    }
    if (dep.subs === link) {
      dep.subs = prevSub;
      if (!prevSub && dep.computed) {
        dep.computed.flags &= -5;
        for (let l = dep.computed.deps; l; l = l.nextDep) {
          removeSub(l, true);
        }
      }
    }
    if (!soft && !--dep.sc && dep.map) {
      dep.map.delete(dep.key);
    }
  }
  function removeDep(link) {
    const { prevDep, nextDep } = link;
    if (prevDep) {
      prevDep.nextDep = nextDep;
      link.prevDep = void 0;
    }
    if (nextDep) {
      nextDep.prevDep = prevDep;
      link.nextDep = void 0;
    }
  }
  function effect(fn, options) {
    if (fn.effect instanceof ReactiveEffect) {
      fn = fn.effect.fn;
    }
    const e = new ReactiveEffect(fn);
    if (options) {
      extend(e, options);
    }
    try {
      e.run();
    } catch (err) {
      e.stop();
      throw err;
    }
    const runner = e.run.bind(e);
    runner.effect = e;
    return runner;
  }
  var shouldTrack = true;
  var trackStack = [];
  function pauseTracking() {
    trackStack.push(shouldTrack);
    shouldTrack = false;
  }
  function resetTracking() {
    const last = trackStack.pop();
    shouldTrack = last === void 0 ? true : last;
  }
  function cleanupEffect(e) {
    const { cleanup } = e;
    e.cleanup = void 0;
    if (cleanup) {
      const prevSub = activeSub;
      activeSub = void 0;
      try {
        cleanup();
      } finally {
        activeSub = prevSub;
      }
    }
  }
  var globalVersion = 0;
  var Link = class {
    constructor(sub, dep) {
      this.sub = sub;
      this.dep = dep;
      this.version = dep.version;
      this.nextDep = this.prevDep = this.nextSub = this.prevSub = this.prevActiveLink = void 0;
    }
  };
  var Dep = class {
    // TODO isolatedDeclarations "__v_skip"
    constructor(computed2) {
      this.computed = computed2;
      this.version = 0;
      this.activeLink = void 0;
      this.subs = void 0;
      this.map = void 0;
      this.key = void 0;
      this.sc = 0;
      this.__v_skip = true;
      if (true) {
        this.subsHead = void 0;
      }
    }
    track(debugInfo) {
      if (!activeSub || !shouldTrack || activeSub === this.computed) {
        return;
      }
      let link = this.activeLink;
      if (link === void 0 || link.sub !== activeSub) {
        link = this.activeLink = new Link(activeSub, this);
        if (!activeSub.deps) {
          activeSub.deps = activeSub.depsTail = link;
        } else {
          link.prevDep = activeSub.depsTail;
          activeSub.depsTail.nextDep = link;
          activeSub.depsTail = link;
        }
        addSub(link);
      } else if (link.version === -1) {
        link.version = this.version;
        if (link.nextDep) {
          const next = link.nextDep;
          next.prevDep = link.prevDep;
          if (link.prevDep) {
            link.prevDep.nextDep = next;
          }
          link.prevDep = activeSub.depsTail;
          link.nextDep = void 0;
          activeSub.depsTail.nextDep = link;
          activeSub.depsTail = link;
          if (activeSub.deps === link) {
            activeSub.deps = next;
          }
        }
      }
      if (activeSub.onTrack) {
        activeSub.onTrack(
          extend(
            {
              effect: activeSub
            },
            debugInfo
          )
        );
      }
      return link;
    }
    trigger(debugInfo) {
      this.version++;
      globalVersion++;
      this.notify(debugInfo);
    }
    notify(debugInfo) {
      startBatch();
      try {
        if (true) {
          for (let head = this.subsHead; head; head = head.nextSub) {
            if (head.sub.onTrigger && !(head.sub.flags & 8)) {
              head.sub.onTrigger(
                extend(
                  {
                    effect: head.sub
                  },
                  debugInfo
                )
              );
            }
          }
        }
        for (let link = this.subs; link; link = link.prevSub) {
          if (link.sub.notify()) {
            ;
            link.sub.dep.notify();
          }
        }
      } finally {
        endBatch();
      }
    }
  };
  function addSub(link) {
    link.dep.sc++;
    if (link.sub.flags & 4) {
      const computed2 = link.dep.computed;
      if (computed2 && !link.dep.subs) {
        computed2.flags |= 4 | 16;
        for (let l = computed2.deps; l; l = l.nextDep) {
          addSub(l);
        }
      }
      const currentTail = link.dep.subs;
      if (currentTail !== link) {
        link.prevSub = currentTail;
        if (currentTail) currentTail.nextSub = link;
      }
      if (link.dep.subsHead === void 0) {
        link.dep.subsHead = link;
      }
      link.dep.subs = link;
    }
  }
  var targetMap = /* @__PURE__ */ new WeakMap();
  var ITERATE_KEY = /* @__PURE__ */ Symbol(
    true ? "Object iterate" : ""
  );
  var MAP_KEY_ITERATE_KEY = /* @__PURE__ */ Symbol(
    true ? "Map keys iterate" : ""
  );
  var ARRAY_ITERATE_KEY = /* @__PURE__ */ Symbol(
    true ? "Array iterate" : ""
  );
  function track(target, type, key) {
    if (shouldTrack && activeSub) {
      let depsMap = targetMap.get(target);
      if (!depsMap) {
        targetMap.set(target, depsMap = /* @__PURE__ */ new Map());
      }
      let dep = depsMap.get(key);
      if (!dep) {
        depsMap.set(key, dep = new Dep());
        dep.map = depsMap;
        dep.key = key;
      }
      if (true) {
        dep.track({
          target,
          type,
          key
        });
      } else {
        dep.track();
      }
    }
  }
  function trigger(target, type, key, newValue, oldValue, oldTarget) {
    const depsMap = targetMap.get(target);
    if (!depsMap) {
      globalVersion++;
      return;
    }
    const run = (dep) => {
      if (dep) {
        if (true) {
          dep.trigger({
            target,
            type,
            key,
            newValue,
            oldValue,
            oldTarget
          });
        } else {
          dep.trigger();
        }
      }
    };
    startBatch();
    if (type === "clear") {
      depsMap.forEach(run);
    } else {
      const targetIsArray = isArray(target);
      const isArrayIndex = targetIsArray && isIntegerKey(key);
      if (targetIsArray && key === "length") {
        const newLength = Number(newValue);
        depsMap.forEach((dep, key2) => {
          if (key2 === "length" || key2 === ARRAY_ITERATE_KEY || !isSymbol(key2) && key2 >= newLength) {
            run(dep);
          }
        });
      } else {
        if (key !== void 0 || depsMap.has(void 0)) {
          run(depsMap.get(key));
        }
        if (isArrayIndex) {
          run(depsMap.get(ARRAY_ITERATE_KEY));
        }
        switch (type) {
          case "add":
            if (!targetIsArray) {
              run(depsMap.get(ITERATE_KEY));
              if (isMap(target)) {
                run(depsMap.get(MAP_KEY_ITERATE_KEY));
              }
            } else if (isArrayIndex) {
              run(depsMap.get("length"));
            }
            break;
          case "delete":
            if (!targetIsArray) {
              run(depsMap.get(ITERATE_KEY));
              if (isMap(target)) {
                run(depsMap.get(MAP_KEY_ITERATE_KEY));
              }
            }
            break;
          case "set":
            if (isMap(target)) {
              run(depsMap.get(ITERATE_KEY));
            }
            break;
        }
      }
    }
    endBatch();
  }
  function reactiveReadArray(array) {
    const raw = /* @__PURE__ */ toRaw(array);
    if (raw === array) return raw;
    track(raw, "iterate", ARRAY_ITERATE_KEY);
    if (/* @__PURE__ */ isShallow(array)) return raw;
    if (!/* @__PURE__ */ isReadonly(array)) return raw.map(toReactive);
    return /* @__PURE__ */ isReactive(array) ? raw.map((item) => toReadonly(toReactive(item))) : raw.map(toReadonly);
  }
  function shallowReadArray(arr) {
    track(arr = /* @__PURE__ */ toRaw(arr), "iterate", ARRAY_ITERATE_KEY);
    return arr;
  }
  function toWrapped(target, item) {
    if (/* @__PURE__ */ isReadonly(target)) {
      return /* @__PURE__ */ isReactive(target) ? toReadonly(toReactive(item)) : toReadonly(item);
    }
    return toReactive(item);
  }
  var arrayInstrumentations = {
    __proto__: null,
    [Symbol.iterator]() {
      return iterator(this, Symbol.iterator, (item) => toWrapped(this, item));
    },
    concat(...args) {
      return reactiveReadArray(this).concat(
        ...args.map((x) => isArray(x) ? reactiveReadArray(x) : x)
      );
    },
    entries() {
      return iterator(this, "entries", (value) => {
        value[1] = toWrapped(this, value[1]);
        return value;
      });
    },
    every(fn, thisArg) {
      return apply(this, "every", fn, thisArg, void 0, arguments);
    },
    filter(fn, thisArg) {
      return apply(
        this,
        "filter",
        fn,
        thisArg,
        (v) => v.map((item) => toWrapped(this, item)),
        arguments
      );
    },
    find(fn, thisArg) {
      return apply(
        this,
        "find",
        fn,
        thisArg,
        (item) => toWrapped(this, item),
        arguments
      );
    },
    findIndex(fn, thisArg) {
      return apply(this, "findIndex", fn, thisArg, void 0, arguments);
    },
    findLast(fn, thisArg) {
      return apply(
        this,
        "findLast",
        fn,
        thisArg,
        (item) => toWrapped(this, item),
        arguments
      );
    },
    findLastIndex(fn, thisArg) {
      return apply(this, "findLastIndex", fn, thisArg, void 0, arguments);
    },
    // flat, flatMap could benefit from ARRAY_ITERATE but are not straight-forward to implement
    forEach(fn, thisArg) {
      return apply(this, "forEach", fn, thisArg, void 0, arguments);
    },
    includes(...args) {
      return searchProxy(this, "includes", args);
    },
    indexOf(...args) {
      return searchProxy(this, "indexOf", args);
    },
    join(separator) {
      return reactiveReadArray(this).join(separator);
    },
    // keys() iterator only reads `length`, no optimization required
    lastIndexOf(...args) {
      return searchProxy(this, "lastIndexOf", args);
    },
    map(fn, thisArg) {
      return apply(this, "map", fn, thisArg, void 0, arguments);
    },
    pop() {
      return noTracking(this, "pop");
    },
    push(...args) {
      return noTracking(this, "push", args);
    },
    reduce(fn, ...args) {
      return reduce(this, "reduce", fn, args);
    },
    reduceRight(fn, ...args) {
      return reduce(this, "reduceRight", fn, args);
    },
    shift() {
      return noTracking(this, "shift");
    },
    // slice could use ARRAY_ITERATE but also seems to beg for range tracking
    some(fn, thisArg) {
      return apply(this, "some", fn, thisArg, void 0, arguments);
    },
    splice(...args) {
      return noTracking(this, "splice", args);
    },
    toReversed() {
      return reactiveReadArray(this).toReversed();
    },
    toSorted(comparer) {
      return reactiveReadArray(this).toSorted(comparer);
    },
    toSpliced(...args) {
      return reactiveReadArray(this).toSpliced(...args);
    },
    unshift(...args) {
      return noTracking(this, "unshift", args);
    },
    values() {
      return iterator(this, "values", (item) => toWrapped(this, item));
    }
  };
  function iterator(self2, method, wrapValue) {
    const arr = shallowReadArray(self2);
    const methodFn = arr[method];
    const iter = methodFn.call(arr);
    if (arr !== self2 && !/* @__PURE__ */ isShallow(self2)) {
      if (iter[Symbol.toStringTag] === "Array Iterator") {
        const wrapped = Object.create(Object.getPrototypeOf(iter));
        wrapped.next = () => wrapResult(iter.next(), wrapValue);
        if (methodFn !== arrayProto[method]) {
          Object.defineProperties(wrapped, {
            return: {
              get() {
                const fn = iter.return;
                return typeof fn === "function" ? fn.bind(iter) : fn;
              }
            },
            throw: {
              get() {
                const fn = iter.throw;
                return typeof fn === "function" ? fn.bind(iter) : fn;
              }
            }
          });
        }
        return wrapped;
      }
      iter._next = iter.next;
      iter.next = () => wrapResult(iter._next(), wrapValue);
    }
    return iter;
  }
  function wrapResult(result, wrapValue) {
    if (!result.done) {
      result.value = wrapValue(result.value);
    }
    return result;
  }
  var arrayProto = Array.prototype;
  function apply(self2, method, fn, thisArg, wrappedRetFn, args) {
    const arr = shallowReadArray(self2);
    const needsWrap = arr !== self2 && !/* @__PURE__ */ isShallow(self2);
    const methodFn = arr[method];
    if (methodFn !== arrayProto[method]) {
      const result2 = methodFn.apply(self2, args);
      return needsWrap ? toReactive(result2) : result2;
    }
    let wrappedFn = fn;
    if (arr !== self2) {
      if (needsWrap) {
        wrappedFn = function(item, index) {
          return fn.call(this, toWrapped(self2, item), index, self2);
        };
      } else if (fn.length > 2) {
        wrappedFn = function(item, index) {
          return fn.call(this, item, index, self2);
        };
      }
    }
    const result = methodFn.call(arr, wrappedFn, thisArg);
    return needsWrap && wrappedRetFn ? wrappedRetFn(result) : result;
  }
  function reduce(self2, method, fn, args) {
    const arr = shallowReadArray(self2);
    const needsWrap = arr !== self2 && !/* @__PURE__ */ isShallow(self2);
    let wrappedFn = fn;
    let wrapInitialAccumulator = false;
    if (arr !== self2) {
      if (needsWrap) {
        wrapInitialAccumulator = args.length === 0;
        wrappedFn = function(acc, item, index) {
          if (wrapInitialAccumulator) {
            wrapInitialAccumulator = false;
            acc = toWrapped(self2, acc);
          }
          return fn.call(this, acc, toWrapped(self2, item), index, self2);
        };
      } else if (fn.length > 3) {
        wrappedFn = function(acc, item, index) {
          return fn.call(this, acc, item, index, self2);
        };
      }
    }
    const result = arr[method](wrappedFn, ...args);
    return wrapInitialAccumulator ? toWrapped(self2, result) : result;
  }
  function searchProxy(self2, method, args) {
    const arr = /* @__PURE__ */ toRaw(self2);
    track(arr, "iterate", ARRAY_ITERATE_KEY);
    const res = arr[method](...args);
    if ((res === -1 || res === false) && /* @__PURE__ */ isProxy(args[0])) {
      args[0] = /* @__PURE__ */ toRaw(args[0]);
      return arr[method](...args);
    }
    return res;
  }
  function noTracking(self2, method, args = []) {
    pauseTracking();
    startBatch();
    const res = (/* @__PURE__ */ toRaw(self2))[method].apply(self2, args);
    endBatch();
    resetTracking();
    return res;
  }
  var isNonTrackableKeys = /* @__PURE__ */ makeMap(`__proto__,__v_isRef,__isVue`);
  var builtInSymbols = new Set(
    /* @__PURE__ */ Object.getOwnPropertyNames(Symbol).filter((key) => key !== "arguments" && key !== "caller").map((key) => Symbol[key]).filter(isSymbol)
  );
  function hasOwnProperty2(key) {
    if (!isSymbol(key)) key = String(key);
    const obj = /* @__PURE__ */ toRaw(this);
    track(obj, "has", key);
    return obj.hasOwnProperty(key);
  }
  var BaseReactiveHandler = class {
    constructor(_isReadonly = false, _isShallow = false) {
      this._isReadonly = _isReadonly;
      this._isShallow = _isShallow;
    }
    get(target, key, receiver) {
      if (key === "__v_skip") return target["__v_skip"];
      const isReadonly2 = this._isReadonly, isShallow2 = this._isShallow;
      if (key === "__v_isReactive") {
        return !isReadonly2;
      } else if (key === "__v_isReadonly") {
        return isReadonly2;
      } else if (key === "__v_isShallow") {
        return isShallow2;
      } else if (key === "__v_raw") {
        if (receiver === (isReadonly2 ? isShallow2 ? shallowReadonlyMap : readonlyMap : isShallow2 ? shallowReactiveMap : reactiveMap).get(target) || // receiver is not the reactive proxy, but has the same prototype
        // this means the receiver is a user proxy of the reactive proxy
        Object.getPrototypeOf(target) === Object.getPrototypeOf(receiver)) {
          return target;
        }
        return;
      }
      const targetIsArray = isArray(target);
      if (!isReadonly2) {
        let fn;
        if (targetIsArray && (fn = arrayInstrumentations[key])) {
          return fn;
        }
        if (key === "hasOwnProperty") {
          return hasOwnProperty2;
        }
      }
      const res = Reflect.get(
        target,
        key,
        // if this is a proxy wrapping a ref, return methods using the raw ref
        // as receiver so that we don't have to call `toRaw` on the ref in all
        // its class methods
        /* @__PURE__ */ isRef(target) ? target : receiver
      );
      if (isSymbol(key) ? builtInSymbols.has(key) : isNonTrackableKeys(key)) {
        return res;
      }
      if (!isReadonly2) {
        track(target, "get", key);
      }
      if (isShallow2) {
        return res;
      }
      if (/* @__PURE__ */ isRef(res)) {
        const value = targetIsArray && isIntegerKey(key) ? res : res.value;
        return isReadonly2 && isObject(value) ? /* @__PURE__ */ readonly(value) : value;
      }
      if (isObject(res)) {
        return isReadonly2 ? /* @__PURE__ */ readonly(res) : /* @__PURE__ */ reactive(res);
      }
      return res;
    }
  };
  var MutableReactiveHandler = class extends BaseReactiveHandler {
    constructor(isShallow2 = false) {
      super(false, isShallow2);
    }
    set(target, key, value, receiver) {
      let oldValue = target[key];
      const isArrayWithIntegerKey = isArray(target) && isIntegerKey(key);
      if (!this._isShallow) {
        const isOldValueReadonly = /* @__PURE__ */ isReadonly(oldValue);
        if (!/* @__PURE__ */ isShallow(value) && !/* @__PURE__ */ isReadonly(value)) {
          oldValue = /* @__PURE__ */ toRaw(oldValue);
          value = /* @__PURE__ */ toRaw(value);
        }
        if (!isArrayWithIntegerKey && /* @__PURE__ */ isRef(oldValue) && !/* @__PURE__ */ isRef(value)) {
          if (isOldValueReadonly) {
            if (true) {
              warn(
                `Set operation on key "${String(key)}" failed: target is readonly.`,
                target[key]
              );
            }
            return true;
          } else {
            oldValue.value = value;
            return true;
          }
        }
      }
      const hadKey = isArrayWithIntegerKey ? Number(key) < target.length : hasOwn(target, key);
      const result = Reflect.set(
        target,
        key,
        value,
        /* @__PURE__ */ isRef(target) ? target : receiver
      );
      if (target === /* @__PURE__ */ toRaw(receiver) && result) {
        if (!hadKey) {
          trigger(target, "add", key, value);
        } else if (hasChanged(value, oldValue)) {
          trigger(target, "set", key, value, oldValue);
        }
      }
      return result;
    }
    deleteProperty(target, key) {
      const hadKey = hasOwn(target, key);
      const oldValue = target[key];
      const result = Reflect.deleteProperty(target, key);
      if (result && hadKey) {
        trigger(target, "delete", key, void 0, oldValue);
      }
      return result;
    }
    has(target, key) {
      const result = Reflect.has(target, key);
      if (!isSymbol(key) || !builtInSymbols.has(key)) {
        track(target, "has", key);
      }
      return result;
    }
    ownKeys(target) {
      track(
        target,
        "iterate",
        isArray(target) ? "length" : ITERATE_KEY
      );
      return Reflect.ownKeys(target);
    }
  };
  var ReadonlyReactiveHandler = class extends BaseReactiveHandler {
    constructor(isShallow2 = false) {
      super(true, isShallow2);
    }
    set(target, key) {
      if (true) {
        warn(
          `Set operation on key "${String(key)}" failed: target is readonly.`,
          target
        );
      }
      return true;
    }
    deleteProperty(target, key) {
      if (true) {
        warn(
          `Delete operation on key "${String(key)}" failed: target is readonly.`,
          target
        );
      }
      return true;
    }
  };
  var mutableHandlers = /* @__PURE__ */ new MutableReactiveHandler();
  var readonlyHandlers = /* @__PURE__ */ new ReadonlyReactiveHandler();
  var toShallow = (value) => value;
  var getProto = (v) => Reflect.getPrototypeOf(v);
  function createIterableMethod(method, isReadonly2, isShallow2) {
    return function(...args) {
      const target = this["__v_raw"];
      const rawTarget = /* @__PURE__ */ toRaw(target);
      const targetIsMap = isMap(rawTarget);
      const isPair = method === "entries" || method === Symbol.iterator && targetIsMap;
      const isKeyOnly = method === "keys" && targetIsMap;
      const innerIterator = target[method](...args);
      const wrap = isShallow2 ? toShallow : isReadonly2 ? toReadonly : toReactive;
      !isReadonly2 && track(
        rawTarget,
        "iterate",
        isKeyOnly ? MAP_KEY_ITERATE_KEY : ITERATE_KEY
      );
      return extend(
        // inheriting all iterator properties
        Object.create(innerIterator),
        {
          // iterator protocol
          next() {
            const { value, done } = innerIterator.next();
            return done ? { value, done } : {
              value: isPair ? [wrap(value[0]), wrap(value[1])] : wrap(value),
              done
            };
          }
        }
      );
    };
  }
  function createReadonlyMethod(type) {
    return function(...args) {
      if (true) {
        const key = args[0] ? `on key "${args[0]}" ` : ``;
        warn(
          `${capitalize(type)} operation ${key}failed: target is readonly.`,
          /* @__PURE__ */ toRaw(this)
        );
      }
      return type === "delete" ? false : type === "clear" ? void 0 : this;
    };
  }
  function createInstrumentations(readonly2, shallow) {
    const instrumentations = {
      get(key) {
        const target = this["__v_raw"];
        const rawTarget = /* @__PURE__ */ toRaw(target);
        const rawKey = /* @__PURE__ */ toRaw(key);
        if (!readonly2) {
          if (hasChanged(key, rawKey)) {
            track(rawTarget, "get", key);
          }
          track(rawTarget, "get", rawKey);
        }
        const { has } = getProto(rawTarget);
        const wrap = shallow ? toShallow : readonly2 ? toReadonly : toReactive;
        if (has.call(rawTarget, key)) {
          return wrap(target.get(key));
        } else if (has.call(rawTarget, rawKey)) {
          return wrap(target.get(rawKey));
        } else if (target !== rawTarget) {
          target.get(key);
        }
      },
      get size() {
        const target = this["__v_raw"];
        !readonly2 && track(/* @__PURE__ */ toRaw(target), "iterate", ITERATE_KEY);
        return target.size;
      },
      has(key) {
        const target = this["__v_raw"];
        const rawTarget = /* @__PURE__ */ toRaw(target);
        const rawKey = /* @__PURE__ */ toRaw(key);
        if (!readonly2) {
          if (hasChanged(key, rawKey)) {
            track(rawTarget, "has", key);
          }
          track(rawTarget, "has", rawKey);
        }
        return key === rawKey ? target.has(key) : target.has(key) || target.has(rawKey);
      },
      forEach(callback, thisArg) {
        const observed = this;
        const target = observed["__v_raw"];
        const rawTarget = /* @__PURE__ */ toRaw(target);
        const wrap = shallow ? toShallow : readonly2 ? toReadonly : toReactive;
        !readonly2 && track(rawTarget, "iterate", ITERATE_KEY);
        return target.forEach((value, key) => {
          return callback.call(thisArg, wrap(value), wrap(key), observed);
        });
      }
    };
    extend(
      instrumentations,
      readonly2 ? {
        add: createReadonlyMethod("add"),
        set: createReadonlyMethod("set"),
        delete: createReadonlyMethod("delete"),
        clear: createReadonlyMethod("clear")
      } : {
        add(value) {
          const target = /* @__PURE__ */ toRaw(this);
          const proto = getProto(target);
          const rawValue = /* @__PURE__ */ toRaw(value);
          const valueToAdd = !shallow && !/* @__PURE__ */ isShallow(value) && !/* @__PURE__ */ isReadonly(value) ? rawValue : value;
          const hadKey = proto.has.call(target, valueToAdd) || hasChanged(value, valueToAdd) && proto.has.call(target, value) || hasChanged(rawValue, valueToAdd) && proto.has.call(target, rawValue);
          if (!hadKey) {
            target.add(valueToAdd);
            trigger(target, "add", valueToAdd, valueToAdd);
          }
          return this;
        },
        set(key, value) {
          if (!shallow && !/* @__PURE__ */ isShallow(value) && !/* @__PURE__ */ isReadonly(value)) {
            value = /* @__PURE__ */ toRaw(value);
          }
          const target = /* @__PURE__ */ toRaw(this);
          const { has, get } = getProto(target);
          let hadKey = has.call(target, key);
          if (!hadKey) {
            key = /* @__PURE__ */ toRaw(key);
            hadKey = has.call(target, key);
          } else if (true) {
            checkIdentityKeys(target, has, key);
          }
          const oldValue = get.call(target, key);
          target.set(key, value);
          if (!hadKey) {
            trigger(target, "add", key, value);
          } else if (hasChanged(value, oldValue)) {
            trigger(target, "set", key, value, oldValue);
          }
          return this;
        },
        delete(key) {
          const target = /* @__PURE__ */ toRaw(this);
          const { has, get } = getProto(target);
          let hadKey = has.call(target, key);
          if (!hadKey) {
            key = /* @__PURE__ */ toRaw(key);
            hadKey = has.call(target, key);
          } else if (true) {
            checkIdentityKeys(target, has, key);
          }
          const oldValue = get ? get.call(target, key) : void 0;
          const result = target.delete(key);
          if (hadKey) {
            trigger(target, "delete", key, void 0, oldValue);
          }
          return result;
        },
        clear() {
          const target = /* @__PURE__ */ toRaw(this);
          const hadItems = target.size !== 0;
          const oldTarget = true ? isMap(target) ? new Map(target) : new Set(target) : void 0;
          const result = target.clear();
          if (hadItems) {
            trigger(
              target,
              "clear",
              void 0,
              void 0,
              oldTarget
            );
          }
          return result;
        }
      }
    );
    const iteratorMethods = [
      "keys",
      "values",
      "entries",
      Symbol.iterator
    ];
    iteratorMethods.forEach((method) => {
      instrumentations[method] = createIterableMethod(method, readonly2, shallow);
    });
    return instrumentations;
  }
  function createInstrumentationGetter(isReadonly2, shallow) {
    const instrumentations = createInstrumentations(isReadonly2, shallow);
    return (target, key, receiver) => {
      if (key === "__v_isReactive") {
        return !isReadonly2;
      } else if (key === "__v_isReadonly") {
        return isReadonly2;
      } else if (key === "__v_isShallow") {
        return shallow;
      } else if (key === "__v_raw") {
        return target;
      }
      return Reflect.get(
        hasOwn(instrumentations, key) && key in target ? instrumentations : target,
        key,
        receiver
      );
    };
  }
  var mutableCollectionHandlers = {
    get: /* @__PURE__ */ createInstrumentationGetter(false, false)
  };
  var readonlyCollectionHandlers = {
    get: /* @__PURE__ */ createInstrumentationGetter(true, false)
  };
  function checkIdentityKeys(target, has, key) {
    const rawKey = /* @__PURE__ */ toRaw(key);
    if (rawKey !== key && has.call(target, rawKey)) {
      const type = toRawType(target);
      warn(
        `Reactive ${type} contains both the raw and reactive versions of the same object${type === `Map` ? ` as keys` : ``}, which can lead to inconsistencies. Avoid differentiating between the raw and reactive versions of an object and only use the reactive version if possible.`
      );
    }
  }
  var reactiveMap = /* @__PURE__ */ new WeakMap();
  var shallowReactiveMap = /* @__PURE__ */ new WeakMap();
  var readonlyMap = /* @__PURE__ */ new WeakMap();
  var shallowReadonlyMap = /* @__PURE__ */ new WeakMap();
  function targetTypeMap(rawType) {
    switch (rawType) {
      case "Object":
      case "Array":
        return 1;
      case "Map":
      case "Set":
      case "WeakMap":
      case "WeakSet":
        return 2;
      default:
        return 0;
    }
  }
  // @__NO_SIDE_EFFECTS__
  function reactive(target) {
    if (/* @__PURE__ */ isReadonly(target)) {
      return target;
    }
    return createReactiveObject(
      target,
      false,
      mutableHandlers,
      mutableCollectionHandlers,
      reactiveMap
    );
  }
  // @__NO_SIDE_EFFECTS__
  function readonly(target) {
    return createReactiveObject(
      target,
      true,
      readonlyHandlers,
      readonlyCollectionHandlers,
      readonlyMap
    );
  }
  function createReactiveObject(target, isReadonly2, baseHandlers, collectionHandlers, proxyMap) {
    if (!isObject(target)) {
      if (true) {
        warn(
          `value cannot be made ${isReadonly2 ? "readonly" : "reactive"}: ${String(
            target
          )}`
        );
      }
      return target;
    }
    if (target["__v_raw"] && !(isReadonly2 && target["__v_isReactive"])) {
      return target;
    }
    if (target["__v_skip"] || !Object.isExtensible(target)) {
      return target;
    }
    const existingProxy = proxyMap.get(target);
    if (existingProxy) {
      return existingProxy;
    }
    const targetType = targetTypeMap(toRawType(target));
    if (targetType === 0) {
      return target;
    }
    const proxy = new Proxy(
      target,
      targetType === 2 ? collectionHandlers : baseHandlers
    );
    proxyMap.set(target, proxy);
    return proxy;
  }
  // @__NO_SIDE_EFFECTS__
  function isReactive(value) {
    if (/* @__PURE__ */ isReadonly(value)) {
      return /* @__PURE__ */ isReactive(value["__v_raw"]);
    }
    return !!(value && value["__v_isReactive"]);
  }
  // @__NO_SIDE_EFFECTS__
  function isReadonly(value) {
    return !!(value && value["__v_isReadonly"]);
  }
  // @__NO_SIDE_EFFECTS__
  function isShallow(value) {
    return !!(value && value["__v_isShallow"]);
  }
  // @__NO_SIDE_EFFECTS__
  function isProxy(value) {
    return value ? !!value["__v_raw"] : false;
  }
  // @__NO_SIDE_EFFECTS__
  function toRaw(observed) {
    const raw = observed && observed["__v_raw"];
    return raw ? /* @__PURE__ */ toRaw(raw) : observed;
  }
  var toReactive = (value) => isObject(value) ? /* @__PURE__ */ reactive(value) : value;
  var toReadonly = (value) => isObject(value) ? /* @__PURE__ */ readonly(value) : value;
  // @__NO_SIDE_EFFECTS__
  function isRef(r) {
    return r ? r["__v_isRef"] === true : false;
  }
  // @__NO_SIDE_EFFECTS__
  function ref(value) {
    return createRef(value, false);
  }
  function createRef(rawValue, shallow) {
    if (/* @__PURE__ */ isRef(rawValue)) {
      return rawValue;
    }
    return new RefImpl(rawValue, shallow);
  }
  var RefImpl = class {
    constructor(value, isShallow2) {
      this.dep = new Dep();
      this["__v_isRef"] = true;
      this["__v_isShallow"] = false;
      this._rawValue = isShallow2 ? value : /* @__PURE__ */ toRaw(value);
      this._value = isShallow2 ? value : toReactive(value);
      this["__v_isShallow"] = isShallow2;
    }
    get value() {
      if (true) {
        this.dep.track({
          target: this,
          type: "get",
          key: "value"
        });
      } else {
        this.dep.track();
      }
      return this._value;
    }
    set value(newValue) {
      const oldValue = this._rawValue;
      const useDirectValue = this["__v_isShallow"] || /* @__PURE__ */ isShallow(newValue) || /* @__PURE__ */ isReadonly(newValue);
      newValue = useDirectValue ? newValue : /* @__PURE__ */ toRaw(newValue);
      if (hasChanged(newValue, oldValue)) {
        this._rawValue = newValue;
        this._value = useDirectValue ? newValue : toReactive(newValue);
        if (true) {
          this.dep.trigger({
            target: this,
            type: "set",
            key: "value",
            newValue,
            oldValue
          });
        } else {
          this.dep.trigger();
        }
      }
    }
  };
  var ComputedRefImpl = class {
    constructor(fn, setter, isSSR) {
      this.fn = fn;
      this.setter = setter;
      this._value = void 0;
      this.dep = new Dep(this);
      this.__v_isRef = true;
      this.deps = void 0;
      this.depsTail = void 0;
      this.flags = 16;
      this.globalVersion = globalVersion - 1;
      this.next = void 0;
      this.effect = this;
      this["__v_isReadonly"] = !setter;
      this.isSSR = isSSR;
    }
    /**
     * @internal
     */
    notify() {
      this.flags |= 16;
      if (!(this.flags & 8) && // avoid infinite self recursion
      activeSub !== this) {
        batch(this, true);
        return true;
      } else if (true) ;
    }
    get value() {
      const link = true ? this.dep.track({
        target: this,
        type: "get",
        key: "value"
      }) : this.dep.track();
      refreshComputed(this);
      if (link) {
        link.version = this.dep.version;
      }
      return this._value;
    }
    set value(newValue) {
      if (this.setter) {
        this.setter(newValue);
      } else if (true) {
        warn("Write operation failed: computed value is readonly");
      }
    }
  };
  // @__NO_SIDE_EFFECTS__
  function computed(getterOrOptions, debugOptions, isSSR = false) {
    let getter;
    let setter;
    if (isFunction(getterOrOptions)) {
      getter = getterOrOptions;
    } else {
      getter = getterOrOptions.get;
      setter = getterOrOptions.set;
    }
    const cRef = new ComputedRefImpl(getter, setter, isSSR);
    if (debugOptions && !isSSR) {
      cRef.onTrack = debugOptions.onTrack;
      cRef.onTrigger = debugOptions.onTrigger;
    }
    return cRef;
  }
  var INITIAL_WATCHER_VALUE = {};
  var cleanupMap = /* @__PURE__ */ new WeakMap();
  var activeWatcher = void 0;
  function onWatcherCleanup(cleanupFn, failSilently = false, owner = activeWatcher) {
    if (owner) {
      let cleanups = cleanupMap.get(owner);
      if (!cleanups) cleanupMap.set(owner, cleanups = []);
      cleanups.push(cleanupFn);
    } else if (!failSilently) {
      warn(
        `onWatcherCleanup() was called when there was no active watcher to associate with.`
      );
    }
  }
  function watch(source, cb, options = EMPTY_OBJ) {
    const { immediate, deep, once, scheduler, augmentJob, call } = options;
    const warnInvalidSource = (s) => {
      (options.onWarn || warn)(
        `Invalid watch source: `,
        s,
        `A watch source can only be a getter/effect function, a ref, a reactive object, or an array of these types.`
      );
    };
    const reactiveGetter = (source2) => {
      if (deep) return source2;
      if (/* @__PURE__ */ isShallow(source2) || deep === false || deep === 0)
        return traverse(source2, 1);
      return traverse(source2);
    };
    let effect2;
    let getter;
    let cleanup;
    let boundCleanup;
    let forceTrigger = false;
    let isMultiSource = false;
    if (/* @__PURE__ */ isRef(source)) {
      getter = () => source.value;
      forceTrigger = /* @__PURE__ */ isShallow(source);
    } else if (/* @__PURE__ */ isReactive(source)) {
      getter = () => reactiveGetter(source);
      forceTrigger = true;
    } else if (isArray(source)) {
      isMultiSource = true;
      forceTrigger = source.some((s) => /* @__PURE__ */ isReactive(s) || /* @__PURE__ */ isShallow(s));
      getter = () => source.map((s) => {
        if (/* @__PURE__ */ isRef(s)) {
          return s.value;
        } else if (/* @__PURE__ */ isReactive(s)) {
          return reactiveGetter(s);
        } else if (isFunction(s)) {
          return call ? call(s, 2) : s();
        } else {
          warnInvalidSource(s);
        }
      });
    } else if (isFunction(source)) {
      if (cb) {
        getter = call ? () => call(source, 2) : source;
      } else {
        getter = () => {
          if (cleanup) {
            pauseTracking();
            try {
              cleanup();
            } finally {
              resetTracking();
            }
          }
          const currentEffect = activeWatcher;
          activeWatcher = effect2;
          try {
            return call ? call(source, 3, [boundCleanup]) : source(boundCleanup);
          } finally {
            activeWatcher = currentEffect;
          }
        };
      }
    } else {
      getter = NOOP;
      warnInvalidSource(source);
    }
    if (cb && deep) {
      const baseGetter = getter;
      const depth = deep === true ? Infinity : deep;
      getter = () => traverse(baseGetter(), depth);
    }
    const scope = getCurrentScope();
    const watchHandle = () => {
      effect2.stop();
      if (scope && scope.active) {
        remove(scope.effects, effect2);
      }
    };
    if (once && cb) {
      const _cb = cb;
      cb = (...args) => {
        try {
          return _cb(...args);
        } finally {
          watchHandle();
        }
      };
    }
    let oldValue = isMultiSource ? new Array(source.length).fill(INITIAL_WATCHER_VALUE) : INITIAL_WATCHER_VALUE;
    const job = (immediateFirstRun) => {
      if (!(effect2.flags & 1) || !effect2.dirty && !immediateFirstRun) {
        return;
      }
      if (cb) {
        const newValue = effect2.run();
        if (immediateFirstRun || deep || forceTrigger || (isMultiSource ? newValue.some((v, i) => hasChanged(v, oldValue[i])) : hasChanged(newValue, oldValue))) {
          const currentWatcher = activeWatcher;
          pauseTracking();
          try {
            if (cleanup) {
              cleanup();
            }
            activeWatcher = effect2;
            const args = [
              newValue,
              // pass undefined as the old value when it's changed for the first time
              oldValue === INITIAL_WATCHER_VALUE ? void 0 : isMultiSource && oldValue[0] === INITIAL_WATCHER_VALUE ? [] : oldValue,
              boundCleanup
            ];
            oldValue = newValue;
            call ? call(cb, 3, args) : (
              // @ts-expect-error
              cb(...args)
            );
          } finally {
            activeWatcher = currentWatcher;
            resetTracking();
          }
        }
      } else {
        effect2.run();
      }
    };
    if (augmentJob) {
      augmentJob(job);
    }
    effect2 = new ReactiveEffect(getter);
    effect2.scheduler = scheduler ? () => scheduler(job, false) : job;
    boundCleanup = (fn) => onWatcherCleanup(fn, false, effect2);
    cleanup = effect2.onStop = () => {
      const cleanups = cleanupMap.get(effect2);
      if (cleanups) {
        if (call) {
          call(cleanups, 4);
        } else {
          for (const cleanup2 of cleanups) cleanup2();
        }
        cleanupMap.delete(effect2);
      }
    };
    if (true) {
      effect2.onTrack = options.onTrack;
      effect2.onTrigger = options.onTrigger;
    }
    if (cb) {
      if (immediate) {
        job(true);
      } else {
        oldValue = effect2.run();
      }
    } else if (scheduler) {
      scheduler(job.bind(null, true), true);
    } else {
      effect2.run();
    }
    watchHandle.pause = effect2.pause.bind(effect2);
    watchHandle.resume = effect2.resume.bind(effect2);
    watchHandle.stop = watchHandle;
    return watchHandle;
  }
  function traverse(value, depth = Infinity, seen) {
    if (depth <= 0 || !isObject(value) || value["__v_skip"]) {
      return value;
    }
    seen = seen || /* @__PURE__ */ new Map();
    if ((seen.get(value) || 0) >= depth) {
      return value;
    }
    seen.set(value, depth);
    depth--;
    if (/* @__PURE__ */ isRef(value)) {
      traverse(value.value, depth, seen);
    } else if (isArray(value)) {
      for (let i = 0; i < value.length; i++) {
        traverse(value[i], depth, seen);
      }
    } else if (isSet(value) || isMap(value)) {
      value.forEach((v) => {
        traverse(v, depth, seen);
      });
    } else if (isPlainObject(value)) {
      for (const key in value) {
        traverse(value[key], depth, seen);
      }
      for (const key of Object.getOwnPropertySymbols(value)) {
        if (Object.prototype.propertyIsEnumerable.call(value, key)) {
          traverse(value[key], depth, seen);
        }
      }
    }
    return value;
  }

  // runtime/web/perf.ts
  var samples = [];
  var canvasWidth = 0;
  var canvasHeight = 0;
  var canvasDpr = 1;
  var lastTs = null;
  var installed = false;
  var WINDOW = 120;
  function pct(values, p) {
    if (values.length === 0) return null;
    const sorted = values.slice().sort((a, b) => a - b);
    const idx = Math.max(1, Math.ceil(p / 100 * sorted.length)) - 1;
    return Math.round(sorted[idx] * 100) / 100;
  }
  function setPerfCanvasSize(width, height, dpr) {
    canvasWidth = Number.isFinite(width) ? Math.round(width) : 0;
    canvasHeight = Number.isFinite(height) ? Math.round(height) : 0;
    canvasDpr = Number.isFinite(dpr) && dpr > 0 ? dpr : 1;
  }
  function trailingFps(samplesIn) {
    let count = 0;
    let total = 0;
    for (let i = samplesIn.length - 1; i >= 0; i--) {
      const value = samplesIn[i].frameMs;
      if (!(value > 0) || !Number.isFinite(value)) continue;
      if (count > 0 && total + value > 1e3) break;
      total += value;
      count += 1;
    }
    return count > 0 && total > 0 ? Math.round(count * 1e3 / total * 100) / 100 : null;
  }
  function hostInfo() {
    var _a2;
    const info = globalThis.__omniletHostInfo;
    return { mode: "web", backend: (_a2 = info == null ? void 0 : info.backend) != null ? _a2 : "browser" };
  }
  function installPerfTracker() {
    if (installed) return;
    installed = true;
    const g = globalThis;
    const rawRaf = g.requestAnimationFrame;
    if (typeof rawRaf !== "function") return;
    g.requestAnimationFrame = (cb) => {
      return rawRaf((ts) => {
        const start = typeof performance !== "undefined" && typeof performance.now === "function" ? performance.now() : Date.now();
        cb(ts);
        const end = typeof performance !== "undefined" && typeof performance.now === "function" ? performance.now() : Date.now();
        if (lastTs !== null) {
          samples.push({ frameMs: ts - lastTs, workMs: end - start });
          if (samples.length > WINDOW) samples.shift();
        }
        lastTs = ts;
      });
    };
  }
  function resetPerfMetrics() {
    samples.length = 0;
    lastTs = null;
  }
  var perfGlobal = globalThis;
  perfGlobal.__omniletGetPerfMetrics = getPerfMetrics;
  perfGlobal.__omniletResetPerfMetrics = resetPerfMetrics;
  function getPerfMetrics() {
    const info = hostInfo();
    const frames = samples.length;
    const frameVals = samples.map((s) => s.frameMs).filter((v) => v > 0);
    const workVals = samples.map((s) => s.workMs);
    return {
      mode: info.mode,
      backend: info.backend,
      width: canvasWidth,
      height: canvasHeight,
      dpr: canvasDpr,
      active: frames > 0,
      frames,
      fps: trailingFps(samples),
      frameMsP50: pct(frameVals, 50),
      frameMsP95: pct(frameVals, 95),
      workMsP50: pct(workVals, 50),
      workMsP95: pct(workVals, 95),
      renderMsP50: null,
      renderMsP95: null,
      rasterMsP50: null,
      rasterMsP95: null
    };
  }

  // runtime/web/expr-evaluator.ts
  var PUNCS = [
    "===",
    "!==",
    "==",
    "!=",
    "<=",
    ">=",
    "&&",
    "||",
    "??",
    "?.",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    ",",
    ".",
    ":",
    "?",
    "+",
    "-",
    "*",
    "/",
    "%",
    "!",
    "=",
    "<",
    ">"
  ];
  function tokenize(src) {
    const toks = [];
    let i = 0;
    while (i < src.length) {
      const c = src[i];
      if (c === " " || c === "	" || c === "\n" || c === "\r") {
        i++;
        continue;
      }
      if (c === "`") return "template literal not in whitelist";
      if (c === "'" || c === '"') {
        const end = src.indexOf(c, i + 1);
        if (end < 0) return "unterminated string literal";
        toks.push({ k: "str", v: src.slice(i, end + 1) });
        i = end + 1;
        continue;
      }
      const id = /^[A-Za-z_$][A-Za-z0-9_$]*/.exec(src.slice(i));
      if (id) {
        toks.push({ k: "id", v: id[0] });
        i += id[0].length;
        continue;
      }
      const num = /^(?:\d+(?:\.\d*)?|\.\d+)/.exec(src.slice(i));
      if (num) {
        toks.push({ k: "num", v: num[0] });
        i += num[0].length;
        continue;
      }
      const punc = PUNCS.find((p) => src.startsWith(p, i));
      if (punc) {
        toks.push({ k: "punc", v: punc });
        i += punc.length;
        continue;
      }
      return `unexpected character '${c}' in expression`;
    }
    return toks;
  }
  var RESERVED_WORDS = /* @__PURE__ */ new Set(["in", "instanceof", "new", "typeof", "void", "delete", "await", "yield", "this"]);
  var ExprParser = class {
    constructor(toks) {
      __publicField(this, "toks", toks);
      __publicField(this, "pos", 0);
    }
    parse() {
      const node = this.ternary();
      if (node && this.pos < this.toks.length) this.die(`unexpected '${this.toks[this.pos].v}'`);
      return node;
    }
    peek() {
      return this.toks[this.pos];
    }
    isPunc(...vs) {
      const t = this.peek();
      return !!t && t.k === "punc" && vs.includes(t.v);
    }
    eat(_v) {
      this.pos++;
    }
    die(reason) {
      throw reason;
    }
    ternary() {
      const test = this.or();
      if (this.isPunc("?")) {
        this.eat("?");
        const yes = this.ternary();
        if (!this.isPunc(":")) this.die("ternary ':' missing");
        this.eat(":");
        return { nt: "cond", test, yes, no: this.ternary() };
      }
      return test;
    }
    or() {
      let l = this.and();
      while (this.isPunc("||")) {
        this.eat("||");
        l = { nt: "log", op: "||", l, r: this.and() };
      }
      return l;
    }
    and() {
      let l = this.equality();
      while (this.isPunc("&&")) {
        this.eat("&&");
        l = { nt: "log", op: "&&", l, r: this.equality() };
      }
      return l;
    }
    equality() {
      let l = this.relational();
      while (this.isPunc("==", "===", "!=", "!==")) {
        const op = this.peek().v;
        this.eat(op);
        l = { nt: "bin", op, l, r: this.relational() };
      }
      if (this.isPunc("=", "??")) this.die(this.isPunc("??") ? "nullish ?? not in whitelist" : "assignment not in whitelist");
      return l;
    }
    relational() {
      let l = this.additive();
      while (this.isPunc("<", "<=", ">", ">=")) {
        const op = this.peek().v;
        this.eat(op);
        l = { nt: "bin", op, l, r: this.additive() };
      }
      return l;
    }
    additive() {
      let l = this.multiplicative();
      while (this.isPunc("+", "-")) {
        const op = this.peek().v;
        this.eat(op);
        l = { nt: "bin", op, l, r: this.multiplicative() };
      }
      return l;
    }
    multiplicative() {
      let l = this.unary();
      while (this.isPunc("*", "/", "%")) {
        const op = this.peek().v;
        this.eat(op);
        l = { nt: "bin", op, l, r: this.unary() };
      }
      return l;
    }
    unary() {
      if (this.isPunc("!", "-", "+")) {
        const op = this.peek().v;
        this.eat(op);
        return { nt: "un", op, e: this.unary() };
      }
      const t = this.peek();
      if ((t == null ? void 0 : t.k) === "id" && RESERVED_WORDS.has(t.v)) this.die(`'${t.v}' not in whitelist`);
      return this.postfix();
    }
    postfix() {
      let base = this.primary();
      for (; ; ) {
        if (this.isPunc(".")) {
          this.eat(".");
          const p = this.peek();
          if (!p || p.k !== "id") this.die("property name expected after .");
          this.eat(p.v);
          base = base.nt === "path" ? { nt: "path", parts: [...base.parts, p.v] } : this.die("member access on non-path");
          continue;
        }
        if (this.isPunc("?.")) this.die("optional chaining not in whitelist");
        if (this.isPunc("(")) this.die("function call not in whitelist");
        if (this.isPunc("[")) this.die("computed access not in whitelist");
        return base;
      }
    }
    primary() {
      const t = this.peek();
      if (!t) this.die("expression ended unexpectedly");
      if (t.k === "num") {
        this.eat(t.v);
        return { nt: "lit", lit: "number", text: t.v };
      }
      if (t.k === "str") {
        this.eat(t.v);
        return { nt: "lit", lit: "string", text: t.v.slice(1, -1) };
      }
      if (t.k === "id") {
        this.eat(t.v);
        if (t.v === "true" || t.v === "false") return { nt: "lit", lit: "boolean", text: t.v };
        if (t.v === "null") return { nt: "lit", lit: "null", text: t.v };
        return { nt: "path", parts: [t.v] };
      }
      if (t.v === "(") {
        this.eat("(");
        if (this.isPunc(")")) this.die("empty parens");
        const inner = this.ternary();
        if (!this.isPunc(")")) this.die("closing ')' missing");
        return inner;
      }
      if (t.v === "{") this.die("object literal not in whitelist");
      if (t.v === "[") this.die("array literal not in whitelist");
      if (t.v === ",") this.die("comma sequence not in whitelist");
      this.die(`unexpected '${t.v}'`);
    }
  };
  function parse(raw) {
    const toks = tokenize(raw);
    if (typeof toks === "string") throw toks;
    const node = new ExprParser(toks).parse();
    if (!node) throw "empty expression";
    return node;
  }
  function evalExpr(raw, scope) {
    return evaluate(parse(raw), scope);
  }
  function evaluate(node, scope) {
    switch (node.nt) {
      case "path": {
        let v = scope;
        for (const part of node.parts) {
          if (v === null || v === void 0) return void 0;
          v = v[part];
        }
        return v;
      }
      case "lit":
        switch (node.lit) {
          case "string":
            return node.text;
          case "number":
            return Number(node.text);
          case "boolean":
            return node.text === "true";
          case "null":
            return null;
        }
        break;
      case "bin": {
        const l = evaluate(node.l, scope);
        const r = evaluate(node.r, scope);
        switch (node.op) {
          case "+":
            return l + r;
          case "-":
            return l - r;
          case "*":
            return l * r;
          case "/":
            return l / r;
          case "%":
            return l % r;
          case "==":
            return l == r;
          // eslint-disable-line eqeqeq — loose equality is a listed row (dsl-spec §1)
          case "===":
            return l === r;
          case "!=":
            return l != r;
          // eslint-disable-line eqeqeq
          case "!==":
            return l !== r;
          case "<":
            return l < r;
          case "<=":
            return l <= r;
          case ">":
            return l > r;
          case ">=":
            return l >= r;
        }
        throw `operator '${node.op}' not in whitelist`;
      }
      case "log": {
        const l = evaluate(node.l, scope);
        return node.op === "&&" ? l ? evaluate(node.r, scope) : l : l ? l : evaluate(node.r, scope);
      }
      case "un": {
        const v = evaluate(node.e, scope);
        switch (node.op) {
          case "!":
            return !v;
          case "-":
            return -v;
          case "+":
            return +v;
        }
        throw `operator '${node.op}' not in whitelist`;
      }
      case "cond":
        return evaluate(node.test, scope) ? evaluate(node.yes, scope) : evaluate(node.no, scope);
    }
  }

  // runtime/web/canvas-compat.ts
  function wrapCanvasContext(native, opts) {
    const dpr = Number.isFinite(opts.devicePixelRatio) && opts.devicePixelRatio > 0 ? opts.devicePixelRatio : 1;
    if (dpr === 1) return native;
    const logical = { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };
    const apply2 = () => {
      var _a2;
      (_a2 = native.setTransform) == null ? void 0 : _a2.call(
        native,
        logical.a * dpr,
        logical.b * dpr,
        logical.c * dpr,
        logical.d * dpr,
        logical.e * dpr,
        logical.f * dpr
      );
    };
    const multiply = (a, b, c, d, e, f) => {
      const L = logical;
      logical.a = L.a * a + L.c * b;
      logical.b = L.b * a + L.d * b;
      logical.c = L.a * c + L.c * d;
      logical.d = L.b * c + L.d * d;
      logical.e = L.a * e + L.c * f + L.e;
      logical.f = L.b * e + L.d * f + L.f;
      apply2();
    };
    const restoreStack = [];
    const wrapped = new Proxy(native, {
      get(target, prop, receiver) {
        if (prop === "translate") return (x, y) => {
          multiply(1, 0, 0, 1, x, y);
        };
        if (prop === "scale") return (x, y) => {
          multiply(x, 0, 0, y, 0, 0);
        };
        if (prop === "rotate") return (angle) => {
          const c = Math.cos(angle), s = Math.sin(angle);
          multiply(c, s, -s, c, 0, 0);
        };
        if (prop === "transform") return (a, b, c, d, e, f) => {
          multiply(a, b, c, d, e, f);
        };
        if (prop === "setTransform") {
          return (a, b, c, d, e, f) => {
            logical.a = a;
            logical.b = b;
            logical.c = c;
            logical.d = d;
            logical.e = e;
            logical.f = f;
            apply2();
          };
        }
        if (prop === "resetTransform") {
          return () => {
            logical.a = 1;
            logical.b = 0;
            logical.c = 0;
            logical.d = 1;
            logical.e = 0;
            logical.f = 0;
            apply2();
          };
        }
        if (prop === "save") {
          return () => {
            var _a2;
            restoreStack.push(__spreadValues({}, logical));
            (_a2 = target.save) == null ? void 0 : _a2.call(target);
          };
        }
        if (prop === "restore") {
          return () => {
            var _a2;
            const prev = restoreStack.pop();
            if (prev) Object.assign(logical, prev);
            (_a2 = target.restore) == null ? void 0 : _a2.call(target);
            apply2();
          };
        }
        const value = Reflect.get(target, prop, receiver);
        return typeof value === "function" ? value.bind(target) : value;
      }
    });
    apply2();
    return wrapped;
  }

  // runtime/web/dom-adapter.ts
  function canMorph(d, host) {
    const h = host;
    return isinstance(host) && typeof d.createElement === "function" && typeof (h == null ? void 0 : h.insertBefore) === "function" && typeof (h == null ? void 0 : h.removeChild) === "function" && (h == null ? void 0 : h.childNodes) !== void 0;
  }
  function isinstance(value) {
    return value !== null && typeof value === "object";
  }
  function nodeArray(nodes) {
    const out = [];
    if (nodes !== void 0) {
      for (let i = 0; i < nodes.length; i++) out.push(nodes[i]);
    }
    return out;
  }
  function isElementNode(node) {
    var _a2;
    return ((_a2 = node.nodeType) != null ? _a2 : 1) === 1;
  }
  function tagOf(node) {
    var _a2;
    return ((_a2 = node.tagName) != null ? _a2 : "").toUpperCase();
  }
  function identityKey(node) {
    if (!isElementNode(node) || typeof node.getAttribute !== "function") return null;
    const tag = tagOf(node);
    const dataKey = node.getAttribute("data-key");
    const inputKey = node.getAttribute("data-omnilet-input-key");
    if (dataKey !== null) return `${tag}\0key\0${dataKey}\0${inputKey != null ? inputKey : ""}`;
    if (inputKey !== null) return `${tag}\0input\0${inputKey}`;
    return null;
  }
  function compatible(node, next) {
    var _a2, _b2;
    if (((_a2 = node.nodeType) != null ? _a2 : 3) !== ((_b2 = next.nodeType) != null ? _b2 : 3)) return false;
    return !isElementNode(node) || tagOf(node) === tagOf(next);
  }
  function nodeContains(parent, node) {
    if (node === null) return false;
    if (parent === node) return true;
    for (const child of nodeArray(parent.childNodes)) {
      if (nodeContains(child, node)) return true;
    }
    return false;
  }
  function patchAttributes(oldEl, newEl) {
    var _a2, _b2, _c, _d, _e;
    const nextAttrs = /* @__PURE__ */ new Map();
    const attrs = newEl.attributes;
    if (attrs !== void 0) {
      for (let i = 0; i < attrs.length; i++) {
        const attr = attrs[i];
        nextAttrs.set(attr.name, attr.value);
      }
    }
    const oldAttrs = oldEl.attributes;
    if (oldAttrs !== void 0) {
      for (let i = 0; i < oldAttrs.length; i++) {
        const name = oldAttrs[i].name;
        if (!nextAttrs.has(name)) (_a2 = oldEl.removeAttribute) == null ? void 0 : _a2.call(oldEl, name);
      }
    }
    for (const [name, value] of nextAttrs) {
      if (((_b2 = oldEl.getAttribute) == null ? void 0 : _b2.call(oldEl, name)) === value) continue;
      if (name === "value" && tagOf(oldEl) === "INPUT") {
        if (((_c = oldEl.value) != null ? _c : "") !== value) {
          (_d = oldEl.setAttribute) == null ? void 0 : _d.call(oldEl, name, value);
          oldEl.value = value;
        }
      } else {
        (_e = oldEl.setAttribute) == null ? void 0 : _e.call(oldEl, name, value);
      }
    }
  }
  function patchNode(oldNode, newNode, state) {
    var _a2, _b2, _c;
    if (!isElementNode(oldNode)) {
      if (((_a2 = oldNode.nodeValue) != null ? _a2 : "") !== ((_b2 = newNode.nodeValue) != null ? _b2 : "")) {
        oldNode.nodeValue = (_c = newNode.nodeValue) != null ? _c : "";
      }
      return;
    }
    patchAttributes(oldNode, newNode);
    patchChildren(oldNode, newNode, state);
  }
  function patchChildren(oldParent, newParent, state) {
    var _a2, _b2, _c, _d, _e, _f, _g, _h, _i;
    const oldList = nodeArray(oldParent.childNodes);
    const newList = nodeArray(newParent.childNodes);
    const used = /* @__PURE__ */ new Set();
    const keyed = /* @__PURE__ */ new Map();
    for (const oldNode of oldList) {
      const key = identityKey(oldNode);
      if (key !== null) {
        const bucket = (_a2 = keyed.get(key)) != null ? _a2 : [];
        bucket.push(oldNode);
        keyed.set(key, bucket);
      }
    }
    const output = [];
    for (let i = 0; i < newList.length; i++) {
      const next = newList[i];
      let match;
      const key = identityKey(next);
      if (key !== null) {
        const bucket = keyed.get(key);
        while (bucket && bucket.length > 0) {
          const candidate = bucket.shift();
          if (!used.has(candidate) && compatible(candidate, next)) {
            match = candidate;
            break;
          }
        }
      }
      if (match === void 0) {
        const candidate = oldList[i];
        if (candidate !== void 0 && !used.has(candidate) && compatible(candidate, next) && identityKey(candidate) === null) {
          match = candidate;
        }
      }
      if (match !== void 0) {
        used.add(match);
        patchNode(match, next, state);
        output.push(match);
      } else {
        output.push(next);
      }
    }
    for (let i = 0; i < output.length; i++) {
      const desired = output[i];
      const current = (_c = (_b2 = oldParent.childNodes) == null ? void 0 : _b2[i]) != null ? _c : null;
      if (current !== desired) {
        if (nodeContains(desired, state.focused)) state.movedFocus = true;
        (_d = oldParent.insertBefore) == null ? void 0 : _d.call(oldParent, desired, current);
      }
    }
    while (((_f = (_e = oldParent.childNodes) == null ? void 0 : _e.length) != null ? _f : 0) > output.length) {
      const last = oldParent.childNodes[((_h = (_g = oldParent.childNodes) == null ? void 0 : _g.length) != null ? _h : 0) - 1];
      (_i = oldParent.removeChild) == null ? void 0 : _i.call(oldParent, last);
    }
  }
  function morphRegion(d, host, html) {
    var _a2, _b2, _c;
    const root = d;
    const focused = root.activeElement !== null && root.activeElement !== void 0 && isElementNode(root.activeElement) ? root.activeElement : null;
    const selection = (focused == null ? void 0 : focused.selectionStart) !== void 0 && focused.selectionStart !== null ? { start: focused.selectionStart, end: (_a2 = focused.selectionEnd) != null ? _a2 : focused.selectionStart } : null;
    const container = (_b2 = d.createElement) == null ? void 0 : _b2.call(d, "div");
    if (container === void 0) {
      host.innerHTML = html;
      return;
    }
    container.innerHTML = html;
    const containerNode = container;
    const state = { focused, movedFocus: false };
    patchChildren(host, containerNode, state);
    if (state.focused !== null && state.movedFocus && nodeContains(host, state.focused)) {
      if (typeof state.focused.focus === "function") state.focused.focus();
      if (selection !== null && typeof state.focused.setSelectionRange === "function") {
        const len = ((_c = state.focused.value) != null ? _c : "").length;
        const clamp = (n) => Math.max(0, Math.min(len, Number.isFinite(n) ? Math.trunc(n) : 0));
        const start = clamp(selection.start);
        const end = clamp(selection.end);
        state.focused.setSelectionRange(start, Math.max(start, end));
      }
    }
  }
  var launched = false;
  function createPage(def2, doc, repaint) {
    var _a2, _b2, _c, _d, _e;
    installPerfTracker();
    const d = doc != null ? doc : defaultDoc();
    const g = globalThis;
    g.omnilet = (_a2 = g.omnilet) != null ? _a2 : {};
    const state = (_b2 = def2.state) != null ? _b2 : {};
    const host = d.querySelector("#app");
    let stopped = false;
    let queued = false;
    let suppressEvents = false;
    const methods = (_c = def2.methods) != null ? _c : {};
    const invoke = (name, args = []) => {
      const fn = methods[name];
      if (typeof fn === "function") fn(...args);
    };
    const buildRegion = () => {
      var _a3;
      return renderTemplate(def2.template, state, (_a3 = def2.methods) != null ? _a3 : {});
    };
    const inputFocusKey = (el) => {
      if (!(el == null ? void 0 : el.getAttribute)) return null;
      const inputKey = el.getAttribute("data-omnilet-input-key");
      if (inputKey === null) return null;
      const dataKey = el.getAttribute("data-key");
      return dataKey === null ? inputKey : `${inputKey}\0${dataKey}`;
    };
    const captureFocus = () => {
      const active = d.activeElement;
      const key = inputFocusKey(active);
      if (key === null) return null;
      const start = typeof (active == null ? void 0 : active.selectionStart) === "number" ? active.selectionStart : 0;
      const end = typeof (active == null ? void 0 : active.selectionEnd) === "number" ? active.selectionEnd : start;
      return { key, start, end };
    };
    const restoreFocus = (saved) => {
      var _a3;
      if (!saved) return;
      const nodes = d.querySelectorAll ? Array.from(d.querySelectorAll("input[data-omnilet-input-key]")) : [];
      const match = nodes.find((el) => inputFocusKey(el) === saved.key);
      if (!match) {
        const active = d.activeElement;
        if (active && typeof active.blur === "function") active.blur();
        return;
      }
      if (typeof match.focus === "function") match.focus();
      if (typeof match.setSelectionRange === "function") {
        const len = ((_a3 = match.value) != null ? _a3 : "").length;
        const clamp = (n) => Math.max(0, Math.min(len, Number.isFinite(n) ? Math.trunc(n) : 0));
        const start = clamp(saved.start);
        const end = clamp(saved.end);
        match.setSelectionRange(start, Math.max(start, end));
      }
    };
    const canvases = /* @__PURE__ */ new Map();
    const canvasElKey = /* @__PURE__ */ new WeakMap();
    const boundCanvases = /* @__PURE__ */ new WeakSet();
    const syncCanvases = () => {
      var _a3, _b3, _c2, _d2, _e2, _f, _g;
      if (!d.querySelectorAll) return;
      const nodes = Array.from(d.querySelectorAll("canvas[data-omnilet-canvas-ready]"));
      for (const el of nodes) {
        const handler = (_a3 = el.getAttribute) == null ? void 0 : _a3.call(el, "data-omnilet-canvas-ready");
        if (!handler) continue;
        const key = (_c2 = (_b3 = el.getAttribute) == null ? void 0 : _b3.call(el, "data-canvas-key")) != null ? _c2 : handler;
        const rect = typeof el.getBoundingClientRect === "function" ? el.getBoundingClientRect() : { width: Number((_d2 = el.width) != null ? _d2 : 0), height: Number((_e2 = el.height) != null ? _e2 : 0) };
        const width = Math.round((_f = rect.width) != null ? _f : 0);
        const height = Math.round((_g = rect.height) != null ? _g : 0);
        if (width <= 0 || height <= 0) continue;
        const dpr = typeof globalThis.devicePixelRatio === "number" ? globalThis.devicePixelRatio : 1;
        setPerfCanvasSize(width, height, dpr);
        const prev = canvases.get(key);
        const activeKey = canvasElKey.get(el);
        if (prev && prev.el === el && prev.width === width && prev.height === height && prev.handler === handler && activeKey === key) continue;
        el.width = Math.round(width * dpr);
        el.height = Math.round(height * dpr);
        const raw = typeof el.getContext === "function" ? el.getContext("2d") : null;
        if (!raw) continue;
        const ctx = wrapCanvasContext(raw, { width, height, devicePixelRatio: dpr });
        canvases.set(key, { ctx, width, height, el, handler });
        canvasElKey.set(el, key);
        invoke(handler, [{ ctx, width, height }]);
        if (!boundCanvases.has(el) && typeof el.addEventListener === "function") {
          boundCanvases.add(el);
          const names = ["enter", "leave", "down", "move", "up"];
          let lastX = 0, lastY = 0, down = false;
          for (const name of names) {
            const domType = name === "enter" ? "pointerenter" : name === "leave" ? "pointerleave" : name === "down" ? "pointerdown" : name === "move" ? "pointermove" : "pointerup";
            el.addEventListener(domType, (ev) => {
              var _a4, _b4, _c3, _d3, _e3;
              const method = (_a4 = el.getAttribute) == null ? void 0 : _a4.call(el, `data-omnilet-pointer-${name}`);
              if (!method) return;
              const rect2 = typeof el.getBoundingClientRect === "function" ? el.getBoundingClientRect() : {};
              const x = Number((_b4 = ev.clientX) != null ? _b4 : 0) - Number((_c3 = rect2.left) != null ? _c3 : 0);
              const y = Number((_d3 = ev.clientY) != null ? _d3 : 0) - Number((_e3 = rect2.top) != null ? _e3 : 0);
              const dx = x - lastX, dy = y - lastY;
              lastX = x;
              lastY = y;
              if (name === "down") {
                down = true;
                const capture = el.setPointerCapture;
                if (capture && typeof ev.pointerId === "number") capture.call(el, ev.pointerId);
              }
              if (name === "up") down = false;
              void down;
              invoke(method, [{ x, y, dx, dy }]);
            });
          }
        }
      }
    };
    const renderRegion = () => {
      const html = buildRegion();
      suppressEvents = true;
      try {
        if (canMorph(d, host)) {
          morphRegion(d, host, html);
        } else {
          const saved = captureFocus();
          if (host) host.innerHTML = html;
          restoreFocus(saved);
        }
      } finally {
        suppressEvents = false;
      }
      syncCanvases();
      if (repaint) repaint();
    };
    const queueFlush = () => {
      if (queued || stopped) return;
      queued = true;
      Promise.resolve().then(() => {
        queued = false;
        renderRegion();
      });
    };
    const runner = effect(() => {
      void buildRegion();
      queueFlush();
    });
    queueFlush();
    const onVis = () => {
      var _a3, _b3;
      if (d.visibilityState === "visible") (_a3 = def2.onShow) == null ? void 0 : _a3.call(def2);
      else (_b3 = def2.onHide) == null ? void 0 : _b3.call(def2);
    };
    d.addEventListener("visibilitychange", onVis);
    const onUnload = () => {
      var _a3;
      (_a3 = def2.onUnload) == null ? void 0 : _a3.call(def2);
    };
    d.addEventListener("beforeunload", onUnload);
    const eventTarget = (ev, selector) => {
      var _a3, _b3, _c2;
      return (_c2 = (_b3 = (_a3 = ev == null ? void 0 : ev.target) == null ? void 0 : _a3.closest) == null ? void 0 : _b3.call(_a3, selector)) != null ? _c2 : null;
    };
    const targetValue = (ev, t) => {
      var _a3;
      if (t && typeof t.value === "string") return t.value;
      if (typeof ((_a3 = ev == null ? void 0 : ev.target) == null ? void 0 : _a3.value) === "string") return ev.target.value;
      return "";
    };
    const onClick = (ev) => {
      const t = eventTarget(ev, "[data-omnilet-event]");
      const method = t == null ? void 0 : t.getAttribute("data-omnilet-event");
      if (method) invoke(method);
    };
    const onInput = (ev) => {
      if (suppressEvents) return;
      const t = eventTarget(ev, "[data-omnilet-input]");
      const method = t == null ? void 0 : t.getAttribute("data-omnilet-input");
      if (method) invoke(method, [{ type: "input", value: targetValue(ev, t) }]);
    };
    const onKeyDown = (ev) => {
      if (suppressEvents || ev.key !== "Enter") return;
      const t = eventTarget(ev, "[data-omnilet-confirm]");
      const method = t == null ? void 0 : t.getAttribute("data-omnilet-confirm");
      if (!method) return;
      if (typeof ev.preventDefault === "function") ev.preventDefault();
      invoke(method, [{ type: "confirm", value: targetValue(ev, t) }]);
    };
    const onFocusIn = (ev) => {
      if (suppressEvents) return;
      const t = eventTarget(ev, "[data-omnilet-focus]");
      const method = t == null ? void 0 : t.getAttribute("data-omnilet-focus");
      if (method) invoke(method, [{ type: "focus", value: targetValue(ev, t) }]);
    };
    const onFocusOut = (ev) => {
      if (suppressEvents) return;
      const t = eventTarget(ev, "[data-omnilet-blur]");
      const method = t == null ? void 0 : t.getAttribute("data-omnilet-blur");
      if (method) invoke(method, [{ type: "blur", value: targetValue(ev, t) }]);
    };
    d.addEventListener("click", onClick);
    d.addEventListener("input", onInput);
    d.addEventListener("keydown", onKeyDown);
    d.addEventListener("focusin", onFocusIn);
    d.addEventListener("focusout", onFocusOut);
    g.omnilet.page = {
      detach: () => {
        if (stopped) return;
        stopped = true;
        runner.effect.stop();
        d.removeEventListener("visibilitychange", onVis);
        d.removeEventListener("beforeunload", onUnload);
        d.removeEventListener("click", onClick);
        d.removeEventListener("input", onInput);
        d.removeEventListener("keydown", onKeyDown);
        d.removeEventListener("focusin", onFocusIn);
        d.removeEventListener("focusout", onFocusOut);
        if (host) host.innerHTML = "";
      }
    };
    (_d = def2.onLoad) == null ? void 0 : _d.call(def2);
    if (!launched) {
      launched = true;
      (_e = globalThis.__omniletOnLaunch) == null ? void 0 : _e.call(globalThis);
    }
  }
  function defaultDoc() {
    const d = globalThis.document;
    if (!d) throw new Error("omnilet web: no document (createPage needs a DOM or an injected doc)");
    return d;
  }
  function renderTemplate(tpl, scope, methods) {
    return renderNodes(tpl, scope, methods);
  }
  function renderNodes(src, scope, methods) {
    let out = "";
    let i = 0;
    while (i < src.length) {
      const lt = src.indexOf("<", i);
      const textEnd = lt < 0 ? src.length : lt;
      out += renderText(src.slice(i, textEnd), scope);
      if (lt < 0) break;
      if (src.startsWith("</", lt)) {
        i = src.indexOf(">", lt) + 1;
        continue;
      }
      const t = parseTag(src, lt);
      if (!t) {
        out += "&lt;";
        i = lt + 1;
        continue;
      }
      const close = findClose(src, t.end, t.tag);
      const inner = close < 0 ? src.slice(t.end) : src.slice(t.end, close - t.tag.length - 3);
      out += renderElement(t.tag, t.attrs, inner, scope, methods);
      i = close < 0 ? src.length : close;
    }
    return out;
  }
  var EVENT_ATTRS = {
    bindready: "data-omnilet-canvas-ready",
    bindpointerenter: "data-omnilet-pointer-enter",
    bindpointerleave: "data-omnilet-pointer-leave",
    bindpointerdown: "data-omnilet-pointer-down",
    bindpointermove: "data-omnilet-pointer-move",
    bindpointerup: "data-omnilet-pointer-up",
    click: "data-omnilet-event",
    bindtap: "data-omnilet-event",
    input: "data-omnilet-input",
    bindinput: "data-omnilet-input",
    confirm: "data-omnilet-confirm",
    bindconfirm: "data-omnilet-confirm",
    focus: "data-omnilet-focus",
    bindfocus: "data-omnilet-focus",
    blur: "data-omnilet-blur",
    bindblur: "data-omnilet-blur"
  };
  var HOOK_ATTRS = /* @__PURE__ */ new Set([
    "data-omnilet-event",
    "data-omnilet-input",
    "data-omnilet-canvas-ready",
    "data-omnilet-pointer-enter",
    "data-omnilet-pointer-leave",
    "data-omnilet-pointer-down",
    "data-omnilet-pointer-move",
    "data-omnilet-pointer-up",
    "data-omnilet-confirm",
    "data-omnilet-focus",
    "data-omnilet-blur"
  ]);
  function escapeAttr(value) {
    return value.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&#x27;");
  }
  function evalKeyToken(raw, item, index) {
    if (raw === "*this") return coerce(item);
    if (raw === "index") return String(index);
    if (item !== null && typeof item === "object" && raw in item) {
      return coerce(item[raw]);
    }
    return raw;
  }
  function renderElement(tag, attrs, inner, scope, methods) {
    var _a2, _b2, _c, _d, _e;
    const forAttr = attrs.find(([k]) => k === "data-for");
    if (forAttr) {
      const list = evalExpr(exprOf(forAttr[1]), scope);
      const itemK = (_b2 = (_a2 = attrs.find(([k]) => k === "data-for-item")) == null ? void 0 : _a2[1]) != null ? _b2 : "item";
      const idxK = (_d = (_c = attrs.find(([k]) => k === "data-for-index")) == null ? void 0 : _c[1]) != null ? _d : "index";
      const keyRaw = (_e = attrs.find(([k]) => k === "data-key")) == null ? void 0 : _e[1];
      const rest2 = attrs.filter(([k]) => !k.startsWith("data-for"));
      const arr = Array.isArray(list) ? list : [];
      return arr.map((v, idx) => {
        const scoped = keyRaw === void 0 ? rest2 : rest2.map(([k, val]) => k === "data-key" ? ["data-key", evalKeyToken(keyRaw, v, idx)] : [k, val]);
        return renderElement(tag, scoped, inner, __spreadProps(__spreadValues({}, scope), { [itemK]: v, [idxK]: idx }), methods);
      }).join("");
    }
    const ifAttr = attrs.find(([k]) => k === "data-if");
    if (ifAttr && !evalExpr(exprOf(ifAttr[1]), scope)) return "";
    const rest = attrs.filter(([k]) => k !== "data-if");
    const rendered = rest.map(([k, v]) => {
      const hook = EVENT_ATTRS[k];
      if (hook) return ` ${hook}="${escapeAttr(renderInterp(v, scope))}"`;
      if (HOOK_ATTRS.has(k)) return ` ${k}="${escapeAttr(renderInterp(v, scope))}"`;
      return ` ${k}="${escapeAttr(renderInterp(v, scope))}"`;
    }).join("");
    return `<${tag}${rendered}>${renderNodes(inner, scope, methods)}</${tag}>`;
  }
  function renderText(text, scope) {
    return text.replace(/\{\{([^{}]*)\}\}/g, (_, e) => coerce(evalExpr(e, scope)));
  }
  function renderInterp(value, scope) {
    return value.replace(/\{\{([^{}]*)\}\}/g, (_, e) => coerce(evalExpr(e, scope)));
  }
  function coerce(v) {
    return v === void 0 || v === null ? "" : String(v);
  }
  function exprOf(marker) {
    const inner = marker.replace(/^\{\{/, "").replace(/\}\}$/, "");
    return inner.trim();
  }
  function parseTag(src, start) {
    const m = /^<([a-zA-Z][\w-]*)((?:\s[^=><\s]+="[^"]*")*)\s*>/.exec(src.slice(start));
    if (!m) return null;
    const attrs = [];
    for (const a of m[2].matchAll(/([^\s=]+)="([^"]*)"/g)) attrs.push([a[1], a[2]]);
    return { tag: m[1], attrs, end: start + m[0].length };
  }
  function findClose(src, from, tag) {
    let depth = 1;
    let i = from;
    for (; ; ) {
      const close = src.indexOf(`</${tag}>`, i);
      if (close < 0) return -1;
      const open = src.indexOf(`<${tag}`, i);
      if (open >= 0 && open < close && isOpenTagAt(src, open, tag)) {
        depth++;
        i = open + tag.length + 1;
        continue;
      }
      depth--;
      if (depth === 0) return close + tag.length + 3;
      i = close + tag.length + 3;
    }
  }
  function isOpenTagAt(src, at, tag) {
    const c = src[at + 1 + tag.length];
    return c === " " || c === "	" || c === "\n" || c === ">" || c === "\r";
  }

  // runtime/web/storage.ts
  var mode = null;
  function probe() {
    var _a2, _b2, _c;
    if (mode !== null) return mode;
    const g = globalThis;
    if (typeof ((_b2 = (_a2 = g.omnilet) == null ? void 0 : _a2.storage) == null ? void 0 : _b2.get) === "function" && typeof g.omnilet.storage.set === "function" && typeof g.cefQuery === "function") {
      mode = "bridge";
    } else if (typeof ((_c = g.localStorage) == null ? void 0 : _c.getItem) === "function" && typeof g.localStorage.setItem === "function") {
      mode = "local";
    } else {
      throw new Error(
        "omnilet.storage: no bridge (window.omnilet.storage + window.cefQuery) and no localStorage \u2014 nowhere to degrade (fail-loud, spec \xA74)"
      );
    }
    return mode;
  }
  var storage = {
    async get(key) {
      return probe() === "bridge" ? bridgeGet(key) : localGet(key);
    },
    async set(key, value) {
      return probe() === "bridge" ? bridgeSet(key, value) : localSet(key, value);
    }
  };
  function bridgeGet(key) {
    const g = globalThis;
    return new Promise((resolve, reject) => {
      let settled = false;
      const settle = (fn) => {
        if (!settled) {
          settled = true;
          fn();
        }
      };
      g.omnilet.storage.get(key, (v) => settle(() => resolve(parseVal(v))));
      g.cefQuery({
        request: JSON.stringify({ m: "omnilet.storage.get", a: key }),
        onSuccess: (v) => settle(() => resolve(parseVal(v))),
        onFailure: (_c, m) => settle(() => reject(new Error(m)))
      });
    });
  }
  function bridgeSet(key, value) {
    const g = globalThis;
    g.omnilet.storage.set(key, value);
    return Promise.resolve();
  }
  function parseVal(v) {
    try {
      const p = JSON.parse(v);
      if (p === null || typeof p === "string") return p;
    } catch (e) {
    }
    return v;
  }
  async function localGet(key) {
    const g = globalThis;
    const v = g.localStorage.getItem(key);
    return v === null ? null : parseVal(v);
  }
  async function localSet(key, value) {
    const g = globalThis;
    g.localStorage.setItem(key, JSON.stringify(value));
  }

  // runtime/web/vendor-entry.ts
  var _a, _b;
  if (typeof globalThis !== "undefined") {
    const g = globalThis;
    const nativeFacade = ((_a = g.omnilet) == null ? void 0 : _a.storage) !== void 0;
    g.omnilet = __spreadValues(__spreadValues({}, (_b = g.omnilet) != null ? _b : {}), nativeFacade ? {} : { storage });
  }
  function createPage2(def2, doc = defaultDoc2()) {
    var _a2, _b2, _c;
    const block = doc.querySelector('script[type="text/omnilet-template"]');
    const template = ((_a2 = block == null ? void 0 : block.textContent) != null ? _a2 : "").trim();
    const pageName = (_c = (_b2 = block == null ? void 0 : block.getAttribute) == null ? void 0 : _b2.call(block, "data-page")) != null ? _c : "";
    const def22 = __spreadProps(__spreadValues({}, def2), { pageName, template, exprs: scanExprs(template) });
    createPage(def22, doc);
  }
  function createApp(config) {
    ;
    globalThis.__omniletOnLaunch = () => {
      var _a2;
      ;
      (_a2 = config.onLaunch) == null ? void 0 : _a2.call(config);
    };
    return config;
  }
  function defaultDoc2() {
    const d = globalThis.document;
    if (!d) throw new Error("omnilet web: no document");
    return d;
  }
  function scanExprs(template) {
    const out = [];
    for (const m of template.matchAll(/\{\{([^{}]*)\}\}/g)) {
      const e = m[1].trim();
      if (e !== "" && !out.includes(e)) out.push(e);
    }
    return out;
  }
  return __toCommonJS(vendor_entry_exports);
})();
;(function () {
  if (typeof OmniletRuntime === "undefined") return;
  if (typeof module !== "undefined" && module.exports) Object.assign(module.exports, OmniletRuntime);
  if (typeof window === "object" && typeof window.require === "undefined") {
    window.require = function () { return OmniletRuntime; };
  }
})();

