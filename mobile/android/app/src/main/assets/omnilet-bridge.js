// Bridge asset injected by ContainerView after omnilet-runtime.js (Task 4.4).
(function () {
  if (!window.OmniLetBridge) {
    window.OmniLetBridge = {};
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
