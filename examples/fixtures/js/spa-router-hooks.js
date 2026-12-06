// Sanitized SPA IR: client router / history API blacklink leftovers
history.pushState({}, "", "https://spa-push.bad.example/p");
history.replaceState(null, null, "https://spa-replace.bad.example/r");
window.history.pushState({}, '', 'https://spa-winpush.bad.example/w');
router.push("https://spa-router.bad.example/x");
router.replace('https://spa-rtrepl.bad.example/y');
this.$router.push("https://spa-vuerouter.bad.example/v");
navigate("https://spa-navigate.bad.example/n");
NextRouter.push("https://spa-next.bad.example/t");
location.assign("https://spa-assign.bad.example/a");
