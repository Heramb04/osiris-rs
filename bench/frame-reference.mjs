import {stillOf,sniffImage} from './reference/frames/original.ts';
import {readFileSync} from 'node:fs';
for(const row of JSON.parse(readFileSync(0,'utf8'))){
  const result=row.bytes?sniffImage(Uint8Array.from(row.bytes)):stillOf(row);
  process.stdout.write(JSON.stringify(result)+'\n');
}
