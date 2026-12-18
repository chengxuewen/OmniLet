// Minimal bridge asset injected by ContainerView (full TS view runtime lands in Task 4.4).
(function () {
  if (!window.OmniLetBridge) {
    window.OmniLetBridge = {};
  }
  window.__omniletLastFrame = null;
  window.__omniletOnFrame = function (frameJson) {
    try {
      window.__omniletLastFrame = JSON.parse(frameJson);
      window.dispatchEvent(new CustomEvent("omnilet-frame", { detail: frameJson }));
    } catch (err) {
      if (window.console) { console.error("bad omnilet frame", err); }
    }
  };
})();
