// Bridge asset injected by ContainerView after omnilet-runtime.js (Task 4.4/4.5).
(function () {
  if (!window.OmniLetBridge) {
    window.OmniLetBridge = {};
  }
  function bridgeGet(key) {
    try {
      if (window.OmniLetBridge && typeof window.OmniLetBridge.storageGet === "function") {
        return window.OmniLetBridge.storageGet(String(key));
      }
    } catch (err) {
      if (window.console) { console.error("omnilet storageGet failed", err); }
    }
    return null;
  }
  function bridgeSet(key, value) {
    try {
      if (window.OmniLetBridge && typeof window.OmniLetBridge.storageSet === "function") {
        window.OmniLetBridge.storageSet(String(key), String(value));
        return true;
      }
    } catch (err) {
      if (window.console) { console.error("omnilet storageSet failed", err); }
    }
    return false;
  }
  window.omnilet = window.omnilet || {};
  window.omnilet.storage = {
    get: function (key, onSuccess) {
      var value = bridgeGet(key);
      if (typeof onSuccess === "function") {
        onSuccess(value);
      }
      return value;
    },
    set: function (key, value) {
      bridgeSet(key, value);
    }
  };
  if (typeof window.cefQuery !== "function") {
    window.cefQuery = function (options) {
      try {
        var req = JSON.parse(options.request || "{}");
        if (req.m === "omnilet.storage.get") {
          var value = bridgeGet(req.a);
          if (typeof options.onSuccess === "function") {
            options.onSuccess(value);
          }
          return;
        }
        if (req.m === "omnilet.storage.set") {
          var args = JSON.parse(req.a || "[]");
          bridgeSet(args[0], args[1]);
          if (typeof options.onSuccess === "function") {
            options.onSuccess("{}");
          }
          return;
        }
        if (typeof options.onFailure === "function") {
          options.onFailure(404, "unknown method");
        }
      } catch (err) {
        if (typeof options.onFailure === "function") {
          options.onFailure(500, String(err));
        }
      }
    };
  }
  window.__omniletState = window.__omniletState || {};
  window.__omniletLastFrame = null;
  window.__omniletOnFrame = function (frameJson) {
    try {
      var frame = JSON.parse(frameJson);
      window.__omniletLastFrame = frame;
      if (window.OmniletRuntime) {
        window.__omniletState = window.OmniletRuntime.applyFrame(window.__omniletState, frame);
      }
      window.dispatchEvent(new CustomEvent("omnilet-frame", { detail: frameJson }));
    } catch (err) {
      if (window.console) { console.error("bad omnilet frame", err); }
    }
  };
  window.__omniletPostEvent = function (eventJson) {
    if (window.OmniLetBridge && window.OmniLetBridge.postEvent) {
      window.OmniLetBridge.postEvent(eventJson);
    }
  };
})();
