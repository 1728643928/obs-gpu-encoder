// SPDX-License-Identifier: GPL-2.0-or-later
// Independent GBE1 byte fixtures. Only run this against the CPU test worker.
import {spawnSync} from 'node:child_process';
import assert from 'node:assert/strict';
import path from 'node:path';
const executable=path.resolve(process.argv[2]);
const u32=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);return b;};
const i64=n=>{const b=Buffer.alloc(8);b.writeBigInt64LE(BigInt(n));return b;};
const cat=(...v)=>Buffer.concat(v);
const blob=b=>cat(u32(b.length),b);
const text=s=>blob(Buffer.from(s));
const msg=(kind,data=Buffer.alloc(0))=>cat(Buffer.from('GBE1'),u32(kind),u32(data.length),u32(0),data);
const result=data=>msg(10,data);
const failure=s=>msg(11,text(s));
const device=(id=0x1020304050607080n)=>cat(u32(3),u32(0x1002),u32(0x13c0),u32(0x1111),
    u32(2),u32(0),i64(id),i64(4096),text('GPU 核显'),text('1002_13c0_1111_2_0'));
const init=(codec='h264',id)=>msg(2,cat(device(id),text(codec),u32(64),u32(64),u32(60000),u32(1001),
    u32(160),u32(2),text('cbr'),text('balanced'),u32(1),u32(6),u32(6),u32(13)));
const header=kind=>result(blob(Buffer.from([0,1,255,kind])));
const frame=msg(3,cat(i64(1001),Buffer.alloc(4096,16),Buffer.alloc(2048,128)));
const packet=result(cat(u32(1),i64(1001),i64(1000),u32(1),blob(Buffer.from([0,128,255]))));
function run(input,expected,status=0){
    const r=spawnSync(executable,[],{input,windowsHide:true,timeout:10000});
    if(r.error)throw r.error;
    assert.equal(r.status,status,r.stderr.toString());
    assert.deepEqual(r.stdout,expected);
}
run(msg(1),result(cat(u32(1),device(),u32(3),text(''),text(''),text('fixture AV1 unavailable'))));
run(cat(init(),frame,msg(4),msg(5)),cat(header(1),packet,result(u32(0)),result()));
run(cat(init('hevc'),msg(5)),cat(header(2),result()));
run(init('h264',1),failure('GPU changed; restart OBS'),1);
run(init('av1'),failure('Fixture refused AV1'),1);
run(frame,failure('Initialization required'),1);
run(cat(init(),msg(3,i64(0))),cat(header(1),failure('Invalid NV12 frame size')),1);
run(msg(1).subarray(0,8),failure('Truncated worker header'),1);
run(msg(1,Buffer.from([0])),failure('Trailing worker message data'),1);
console.log('PASS GBE1 worker framing, negotiation, plane order, error propagation and termination');
