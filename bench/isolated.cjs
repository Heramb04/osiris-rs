// Test preload for a disposable standalone build. Block outgoing sockets and
// supply deterministic replies for the local monitor. No user environment.
const net=require('node:net');
net.Socket.prototype.connect=function(){throw Error('Outbound connection disabled in fixture')};
globalThis.fetch=async input=>{
  const {origin,pathname}=new URL(input.url||input);
  if(origin==='http://127.0.0.1:4000'&&pathname==='/health')
    return Response.json({status:'ok',sanctions_entries:20});
  if(origin!=='http://127.0.0.1:3000'||!pathname.startsWith('/api/'))throw Error('Unexpected fixture URL');
  if(pathname==='/api/earthquakes')return new Response(null,{status:502});
  return Response.json({news:[1],events:[1],total:91,satellites:[1],fires:[1],source:'FIRMS',
    kp_available:true,kp_index:0,count:32,frames:[1],stations:[1],timestamp:new Date().toISOString(),
    regions:['a','b'],pendingRegions:['b'],outages:[],zones:[1],totalHeadlines:1,configured:false});
};
