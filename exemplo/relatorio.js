function agora() { return new Date(); }
function limite() { return Date.now() / 1000; }
function ordena(a, b) { return a.toISOString() < b.toISOString(); }
function rotulo() { return new Date().toLocaleString(); }
console.log("gerado em", new Date().toLocaleString());
function prazo(inicio) { return new Date(inicio.getTime() + 86400000); }
