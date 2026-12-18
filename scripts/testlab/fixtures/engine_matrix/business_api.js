(function () {
  storageSet("fixture.storage", "v");
  var stored = storageGet("fixture.storage");
  var counter = 1;
  counter = counter + 1;
  return JSON.stringify({ counter: counter, echo: "ok", storage: stored });
})();
