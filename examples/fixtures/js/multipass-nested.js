// nested multipass obfuscation fixture
var b = String.fromCharCode(104,116,116,112,115,58,47,47,110,101,115,116,101,100,46,112,97,115,115,46,98,97,100,46,101,120,97,109,112,108,101,47,120);
var c = decodeURIComponent("https%3A%2F%2Furi.pass.bad.example%2Fy");
var d = "x/elpmaxe.dab.ver//:sptth".split("").reverse().join("");
// nested atob of absolute URL
var e = atob("aHR0cHM6Ly9hdG9iLnBhc3MuYmFkLmV4YW1wbGUveg==");
// double-wrap: base64 of fromChar-like URL already
document.write("<a href=\"https://write.pass.bad.example/w\">x</a>");
// multipass: atob returns HTML with entity-ish plain URL
var f = atob("aHR0cHM6Ly9kb3VibGUucGFzcy5iYWQuZXhhbXBsZS9k");
