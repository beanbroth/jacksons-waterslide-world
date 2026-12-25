// A phone may take the GPU away while the page is in the background. Nothing drawn survives that, so start again
const canvas = document.getElementById('view');
canvas.addEventListener('webglcontextlost', event => event.preventDefault());
canvas.addEventListener('webglcontextrestored', () => location.reload());
document.addEventListener('visibilitychange', () => {
  if (!document.hidden && canvas.getContext('webgl2')?.isContextLost()) location.reload();
});
