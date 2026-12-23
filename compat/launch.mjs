// Opt in for a single standalone server process. No changes to the build on disk.
// Keep routing, middleware, method validation and HTTP responses inside Next.
import {createRequire} from 'node:module';
import {resolve,join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHealth} from './health.mjs';

const pathname='/api/health/feeds';
export function install(route,create=createHealth,warn=console.warn){
  if(route?.definition?.pathname!==pathname || route.definition.kind!=='APP_ROUTE'
     || typeof route.resolveHandler!=='function')return false;
  const original=route.resolveHandler;
  let worker,failed=false;
  route.resolveHandler=function(method){
    const handler=original.call(this,method);
    if(method!=='GET'||typeof handler!=='function')return handler;
    return async function(request,...args){
      if(request.method!=='GET'||new URL(request.url).pathname!==pathname)
        return handler.call(this,request,...args);
      if(!failed){
        try{
          worker??=create();
          const reply=await worker.GET(request);
          if(!(reply instanceof Response)||!reply.ok)throw Error('Invalid health response');
          reply.headers.set('X-Osiris-Health','rust');
          return reply;
        }catch{
          worker?.close();
          if(!failed)warn('Osiris health worker unavailable. Using the original handler until restart.');
          failed=true;
        }
      }
      const reply=await handler.call(this,request,...args);
      reply.headers.set('X-Osiris-Health','original');
      return reply;
    };
  };
  return true;
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  if(process.argv.length!==3)throw Error('Expected one path to a trusted standalone build');
  const build=resolve(process.argv[2]);
  const require=createRequire(import.meta.url);
  Object.assign(process.env,{HOSTNAME:'127.0.0.1',PORT:'3000',NODE_ENV:'production',
    NEXT_TELEMETRY_DISABLED:'1',INTEL_URL:'http://127.0.0.1:4000'});
  for(const name of ['UMAMI_WEBSITE_ID','SCANNER_URL','SCANNER_KEY','OSIRIS_CLEF_DIR'])
    delete process.env[name];
  require(join(build,'server.js'));
  let installed=false;
  try{
    const version=require(join(build,'node_modules/next/package.json')).version;
    if(version==='16.4.6'){
      const {routeModule}=require(join(build,'.next/server/app/api/health/feeds/route.js'));
      installed=install(routeModule);
    }
  }catch{/* A different build can still serve its existing routes. */}
  if(!installed)console.warn('Unsupported standalone build. Keeping the original feed handler.');
}
