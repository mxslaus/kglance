function isPreview(window) {
    return window &&
        String(window.resourceClass) === "kglance" &&
        String(window.caption).startsWith("Kglance - ");
}

let previousWindow = workspace.activeWindow;

workspace.windowRemoved.connect(function(window) {
    if (previousWindow === window) {
        previousWindow = null;
    }
});

workspace.windowActivated.connect(function(window) {
    const previous = previousWindow;
    previousWindow = window;

    if (!previous || previous === window) {
        return;
    }

    if (isPreview(previous)) {
        if (window && String(window.resourceClass) === "kglance") {
            return;
        }

        previous.closeWindow();
    }
});
