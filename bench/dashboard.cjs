// A keyless, offline dashboard. Only the synthetic camera catalogue is present.
require('./isolated.cjs');
globalThis.fetch=async input=>{
  const {pathname}=new URL(input.url||input);
  if(pathname==='/api/cctv')return Response.json({cameras:[{id:1},{id:2}]});
  return new Response(null,{status:503});
};
