// SPDX-License-Identifier: GPL-2.0-or-later
// Both Windows binaries link the same static archive. No registry dependencies.
import path from 'node:path';
import {spawnSync} from 'node:child_process';
import {existsSync,readdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';

const root=fileURLToPath(new URL('../',import.meta.url));
const rustc=process.env.RUSTC||'rustc';
function exec(program,args){
    const result=spawnSync(program,args,{cwd:root,encoding:'utf8',windowsHide:true,
        env:{...process.env,CARGO_NET_OFFLINE:'true'}});
    if(result.error)throw new Error(`Cannot run ${program}. This branch requires an existing Rust compiler and standard library. ${result.error.message}`);
    const output=result.stdout+'\n'+result.stderr;
    if(result.status!==0)throw new Error(`${program} failed\n${output}`);
    return output;
}

export function buildRust({windows,tests}){
    const target=windows?['--target','x86_64-pc-windows-gnu']:[];
    if(tests)process.stdout.write(exec('cargo',['test','--lib','--offline','--locked']));
    const libdir=exec(rustc,[...target,'--print','target-libdir']).split(/\r?\n/)[0].trim();
    if(!existsSync(libdir)||!readdirSync(libdir).some(f=>/^libstd-.*\.rlib$/.test(f)))
        throw Error('Missing preinstalled Rust standard library at '+libdir);
    const output='build/lib/libgpu_bridge.a';
    const report=exec(rustc,['--edition=2021','--crate-name','gpu_bridge','--crate-type','staticlib',
        ...target,'-C','panic=unwind','-C','opt-level=2','-C','overflow-checks=yes',
        '--remap-path-prefix='+path.resolve(root)+'=.','--print','native-static-libs',
        'rust/lib.rs','-o',output]);
    const match=report.match(/native-static-libs:\s*([^\r\n]+)/);
    if(!match||!existsSync(path.join(root,output)))throw Error('Rust static library or native link list missing.\n'+report);
    const libraries=match[1].trim().split(/\s+/);
    if(libraries.some(flag=>!flag.startsWith('-l')))throw Error('Unsupported Rust linker flags: '+match[1]);
    // Keep compiler-provided dependencies in their original order. Some MinGW
    // configurations keep static support archives outside the Rust sysroot.
    const dirs=[libdir,path.join(libdir,'self-contained'),process.env.GBE_RUST_NATIVE_DIR]
        .filter(d=>d&&existsSync(d)).map(d=>'-L'+d);
    process.stdout.write(report);
    return [output,...dirs,...libraries];
}
