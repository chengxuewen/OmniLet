(function () {
  function send(payload) {
    return window.webkit.messageHandlers.omniletBridge.postMessage(payload);
  }
  window.OmniLetBridge = {
    storageSet: function (key, value) {
      return send({ op: 'storageSet', key: String(key), value: String(value) });
    },
    storageGet: function (key) {
      return send({ op: 'storageGet', key: String(key) });
    },
    postEvent: function (json) {
      return send({ op: 'postEvent', json: String(json) });
    }
  };
  window.__omniletState = window.__omniletState || {};
  window.__omniletLastFrame = null;
  window.__omniletOnFrame = function (frameJson) {
    try {
      var frame = JSON.parse(frameJson);
      window.__omniletLastFrame = frame;
      if (window.OmniletRuntime) {
        window.__omniletState = window.OmniletRuntime.applyFrame(window.__omniletState, frame);
      }
      window.dispatchEvent(new CustomEvent('omnilet-frame', { detail: frameJson }));
    } catch (err) {
      if (window.console) { console.error('bad omnilet frame', err); }
    }
  };
  window.__omniletPostEvent = function (eventJson) {
    if (window.OmniLetBridge && window.OmniLetBridge.postEvent) {
      window.OmniLetBridge.postEvent(eventJson);
    }
  };
})();
