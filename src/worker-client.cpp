// SPDX-License-Identifier: GPL-2.0-or-later
#define NOMINMAX
#include <windows.h>
#include <atomic>
#include <cstring>
#include <stdexcept>
#include "worker-client.hpp"
#include "bridge.hpp"
#include "wire-header.hpp"
namespace gbe {
static std::wstring worker_exe,worker_dir;
static std::atomic<unsigned> serial{0};
void set_worker_location(const std::wstring& executable,const std::wstring& directory){
    worker_exe=executable;worker_dir=directory;
}
namespace {
struct Channel {
    HANDLE pipe=INVALID_HANDLE_VALUE,process=nullptr,job=nullptr;
    Channel() {
        if(worker_exe.empty())throw std::runtime_error("Worker location is unavailable");
        auto pipe_name=L"\\\\.\\pipe\\OBS-GPU-Bridge-"+std::to_wstring(GetCurrentProcessId())+L"-"+
                       std::to_wstring(++serial)+L"-"+std::to_wstring(GetTickCount64());
        pipe=CreateNamedPipeW(pipe_name.c_str(),PIPE_ACCESS_DUPLEX|FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE|PIPE_READMODE_BYTE|PIPE_WAIT|PIPE_REJECT_REMOTE_CLIENTS,1,1048576,1048576,0,nullptr);
        if(pipe==INVALID_HANDLE_VALUE)throw std::runtime_error("Cannot create worker pipe");
        SECURITY_ATTRIBUTES sa={sizeof(sa),nullptr,TRUE};
        HANDLE child=CreateFileW(pipe_name.c_str(),GENERIC_READ|GENERIC_WRITE,0,&sa,OPEN_EXISTING,0,nullptr);
        if(child==INVALID_HANDLE_VALUE){CloseHandle(pipe);pipe=INVALID_HANDLE_VALUE;throw std::runtime_error("Cannot connect worker pipe");}
        OVERLAPPED connect={};connect.hEvent=CreateEventW(nullptr,TRUE,FALSE,nullptr);
        if(!connect.hEvent){
            CloseHandle(child);CloseHandle(pipe);pipe=INVALID_HANDLE_VALUE;
            throw std::runtime_error("Cannot create worker connection event");
        }
        BOOL connected=ConnectNamedPipe(pipe,&connect);
        const DWORD code=connected?ERROR_SUCCESS:GetLastError();
        bool timed_out=false;
        if(code==ERROR_IO_PENDING){
            DWORD done=0;
            auto wait=WaitForSingleObject(connect.hEvent,5000);
            timed_out=wait==WAIT_TIMEOUT;
            if(wait!=WAIT_OBJECT_0)CancelIoEx(pipe,&connect);
            // OVERLAPPED and its event must outlive completion, even on cancellation.
            connected=GetOverlappedResult(pipe,&connect,&done,TRUE)&&wait==WAIT_OBJECT_0;
        }
        CloseHandle(connect.hEvent);
        if(!connected&&code!=ERROR_PIPE_CONNECTED){
            CloseHandle(child);CloseHandle(pipe);pipe=INVALID_HANDLE_VALUE;
            throw std::runtime_error(timed_out?"Worker pipe connection timed out":"Cannot accept worker pipe");
        }
        HANDLE nul=CreateFileW(L"NUL",GENERIC_WRITE,FILE_SHARE_READ|FILE_SHARE_WRITE,&sa,OPEN_EXISTING,0,nullptr);
        SIZE_T attribute_size=0;InitializeProcThreadAttributeList(nullptr,1,0,&attribute_size);
        std::vector<uint8_t> attribute_buffer(attribute_size);
        auto attributes=reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(attribute_buffer.data());
        bool initialized=!!InitializeProcThreadAttributeList(attributes,1,0,&attribute_size);
        HANDLE inherited[]={child,nul};
        bool updated=initialized&&!!UpdateProcThreadAttribute(attributes,0,PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                                         inherited,sizeof(inherited),nullptr,nullptr);
        STARTUPINFOEXW startup={};startup.StartupInfo.cb=sizeof(startup);
        startup.StartupInfo.dwFlags=STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput=child;startup.StartupInfo.hStdOutput=child;startup.StartupInfo.hStdError=nul;
        startup.lpAttributeList=attributes;
        PROCESS_INFORMATION pi={};
        std::wstring command=L"\""+worker_exe+L"\"";
        BOOL ok=updated&&CreateProcessW(worker_exe.c_str(),&command[0],nullptr,nullptr,TRUE,
                         CREATE_NO_WINDOW|EXTENDED_STARTUPINFO_PRESENT,nullptr,
                         worker_dir.empty()?nullptr:worker_dir.c_str(),&startup.StartupInfo,&pi);
        if(initialized)DeleteProcThreadAttributeList(attributes);
        CloseHandle(child);if(nul!=INVALID_HANDLE_VALUE)CloseHandle(nul);
        if(!ok){CloseHandle(pipe);pipe=INVALID_HANDLE_VALUE;throw std::runtime_error("Cannot start encoding worker (check installation and DLL dependencies)");}
        process=pi.hProcess;CloseHandle(pi.hThread);
        job=CreateJobObjectW(nullptr,nullptr);
        if(job){
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits={};
            limits.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if(!SetInformationJobObject(job,JobObjectExtendedLimitInformation,&limits,sizeof(limits))||
               !AssignProcessToJobObject(job,process)){CloseHandle(job);job=nullptr;}
        }
    }
    ~Channel(){
        if(pipe!=INVALID_HANDLE_VALUE){CancelIoEx(pipe,nullptr);CloseHandle(pipe);}
        if(process){
            if(WaitForSingleObject(process,1000)==WAIT_TIMEOUT){TerminateProcess(process,1);WaitForSingleObject(process,2000);}
            CloseHandle(process);
        }
        if(job)CloseHandle(job);
    }
    void io(void* data,size_t size,bool writing,ULONGLONG deadline){
        auto p=static_cast<uint8_t*>(data);
        while(size){
            if(GetTickCount64()>=deadline)throw std::runtime_error("Encoding worker timed out");
            OVERLAPPED ov={};ov.hEvent=CreateEventW(nullptr,TRUE,FALSE,nullptr);
            if(!ov.hEvent)throw std::runtime_error("Cannot create worker I/O event");
            DWORD done=0,chunk=DWORD(size>1048576?1048576:size);
            BOOL ok=writing?WriteFile(pipe,p,chunk,&done,&ov):ReadFile(pipe,p,chunk,&done,&ov);
            DWORD error=ok?ERROR_SUCCESS:GetLastError();
            if(!ok&&error==ERROR_IO_PENDING){
                auto now=GetTickCount64();DWORD left=now<deadline?DWORD(deadline-now):0;
                if(WaitForSingleObject(ov.hEvent,left)!=WAIT_OBJECT_0){
                    CancelIoEx(pipe,&ov);GetOverlappedResult(pipe,&ov,&done,TRUE);CloseHandle(ov.hEvent);
                    throw std::runtime_error("Encoding worker timed out");
                }
                ok=GetOverlappedResult(pipe,&ov,&done,FALSE);
            }
            CloseHandle(ov.hEvent);
            if(!ok||!done)throw std::runtime_error("Encoding worker disconnected");
            p+=done;size-=done;
        }
    }
    std::vector<uint8_t> response;
    std::string error;
    uint32_t request(uint32_t kind,GbBytes body,DWORD timeout) {
        if(body.len>wire::limit)throw std::runtime_error("Frame exceeds worker message limit");
        wire::Header h;h.kind=kind;h.length=uint32_t(body.len);
        const auto deadline=GetTickCount64()+timeout;
        io(&h,sizeof(h),true,deadline);
        if(body.len)io(const_cast<uint8_t*>(body.data),body.len,true,deadline);
        io(&h,sizeof(h),false,deadline);
        if(h.magic_value!=wire::magic||h.length>wire::limit)throw std::runtime_error("Invalid worker response");
        response.resize(h.length);
        if(h.length)io(response.data(),response.size(),false,deadline);
        return h.kind;
    }
    static uint32_t exchange(void* ctx,uint32_t kind,GbBytes body,uint32_t timeout,GbBytes* out) noexcept {
        auto& channel=*static_cast<Channel*>(ctx);
        try {
            auto result=channel.request(kind,body,timeout);
            *out=view(channel.response);
            return result;
        } catch(const std::exception& e) {
            try {channel.error=e.what();*out=view(channel.error);return 0;}catch(...) {}
        } catch(...) {}
        *out=view("Worker transport failed");return 0;
    }
    GbTransport transport() noexcept {return {this,exchange};}
};
int32_t collect(void* ctx,const GbCapability* value) noexcept {
    try {
        auto& a=value->adapter;
        Capability c;
        c.adapter={a.index,a.vendor,a.device,a.subsystem,a.revision,a.ordinal,
                   a.luid,a.dedicated,copy_text(a.name),copy_text(a.identity)};
        c.mask=value->mask;
        for(size_t i=0;i<c.reasons.size();++i)c.reasons[i]=copy_text(value->reasons[i]);
        static_cast<std::vector<Capability>*>(ctx)->push_back(std::move(c));
        return 1;
    }catch(...) {return 0;}
}
}
std::vector<Capability> worker_capabilities(){
    Channel channel;
    std::vector<Capability> result;
    check_rust(gb_discover(channel.transport(),&result,collect));
    return result;
}
struct WorkerEncoder::Impl {
    Channel channel;
    GbClient* client=nullptr;
    // Drop may issue Stop. The channel must still be alive during that call.
    ~Impl(){gb_client_close(client);}
};
WorkerEncoder::WorkerEncoder()=default;
WorkerEncoder::~WorkerEncoder()=default;
bool WorkerEncoder::open(const Adapter& a,const Codec& c,const Settings& s,std::string& error){
    try {
        impl_.reset();
        extra_.clear();
        auto pending=std::make_unique<Impl>();
        auto device=view(a);
        auto settings=view(s);
        GbBytes header{};
        check_rust(gb_client_open(pending->channel.transport(),&device,view(c.id),&settings,&pending->client,&header));
        extra_.assign(header.data,header.data+header.len);
        impl_=std::move(pending);
        return true;
    }catch(const std::exception& e){error=e.what();return false;}
}
bool WorkerEncoder::send(const uint8_t* y,int py,const uint8_t* uv,int puv,int64_t pts,std::string& error){
    try {
        check_rust(gb_client_send(impl_?impl_->client:nullptr,y,py,uv,puv,pts));
        return true;
    }catch(const std::exception& e){error=e.what();return false;}
}
bool WorkerEncoder::flush(std::string& error){
    try {
        check_rust(gb_client_flush(impl_?impl_->client:nullptr));
        return true;
    }catch(const std::exception& e){error=e.what();return false;}
}
bool WorkerEncoder::receive(Packet& packet){
    GbPacket p{};
    if(!impl_||!gb_client_receive(impl_->client,&p))return false;
    packet.pts=p.pts;packet.dts=p.dts;packet.key=p.key!=0;
    if(p.data.len)packet.bytes.assign(p.data.data,p.data.data+p.data.len);
    else packet.bytes.clear();
    return true;
}
unsigned WorkerEncoder::encoded_packets() const {
    return impl_?gb_client_count(impl_->client):0;
}
}
