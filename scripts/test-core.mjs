// SPDX-License-Identifier: GPL-2.0-or-later
// Portable Linux x64 regression runner. No network, OBS runtime or GPU.
import fs from 'node:fs';
import path from 'node:path';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {buildRust} from './rust-core.mjs';
const root=fileURLToPath(new URL('../',import.meta.url));
if(process.platform!=='linux'||process.arch!=='x64')throw Error('Use scripts/build.mjs --tests on Windows x64');
fs.mkdirSync(path.join(root,'build/lib'),{recursive:true});
function run(cmd,args){
    const p=spawnSync(cmd,args,{cwd:root,stdio:'inherit',timeout:120000});
    if(p.error||p.status!==0)throw p.error||Error(cmd+' exited with '+p.status);
}
function build(id,inputs,libs=[]){
    run(process.env.CXX||'g++',['-std=c++17','-Wall','-Wextra','-Wpedantic','-Isrc',
        '-fsanitize=undefined','-fno-sanitize-recover=all',...inputs,...libs,'-o','build/'+id]);
}
const fixture=['-DGBE_TEST_BACKEND','src/worker.cpp','tests/fixture-backend.cpp'];
build('protocol-test',['tests/protocol-test.cpp']);
run('./build/protocol-test',[]);
build('native-shim-test',[...fixture,'tests/native-shim-test.cpp']);
run('./build/native-shim-test',[]);
if(process.argv.includes('--native-only')){
    console.log('SKIP Rust and cross-language checks (--native-only)');
}else{
    const core=buildRust({windows:false,tests:true});
    for(const name of ['adapter-policy-test','packet-delay-test','rust-bridge-test']){
        build(name,['tests/'+name+'.cpp'],core);
        run('./build/'+name,[]);
    }
    build('fixture-worker',fixture,core);
    run(process.execPath,['scripts/test-worker.mjs','build/fixture-worker']);
}
