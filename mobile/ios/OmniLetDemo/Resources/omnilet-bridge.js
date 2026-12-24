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
})();
