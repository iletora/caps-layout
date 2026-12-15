#![cfg_attr(not(test), windows_subsystem = "windows")]

use std::{cell::Cell,mem::{size_of,zeroed},ptr::null};

type Handle = isize;
type Callback = unsafe extern "system" fn(i32,usize,isize)->isize;

#[repr(C)]
struct Gui {
    size:u32, flags:u32, active:Handle, focus:Handle,
    other_windows:[Handle;4], caret_rect:[i32;4],
}
#[repr(C)]
struct Msg {
    window:Handle, id:u32, w:usize, l:isize, time:u32, point:[i32;2], private:u32,
}
#[repr(C)]
struct Key {
    vk:u32, scan:u32, flags:u32, time:u32, extra:usize,
}
#[link(name="kernel32")]
unsafe extern "system" {
    fn CreateMutexW(attributes:usize,owned:i32,name:*const u16)->Handle;
    fn GetLastError()->u32;
    fn GetModuleHandleW(name:*const u16)->Handle;
}
#[link(name="user32")]
unsafe extern "system" {
    fn SetWindowsHookExW(kind:i32,callback:Callback,module:Handle,thread:u32)->Handle;
    fn UnhookWindowsHookEx(h:Handle)->i32;
    fn CallNextHookEx(h:Handle,code:i32,w:usize,l:isize)->isize;
    fn GetMessageW(msg:*mut Msg,window:Handle,min:u32,max:u32)->i32;
    fn GetGUIThreadInfo(thread:u32,info:*mut Gui)->i32;
    fn GetWindowThreadProcessId(window:Handle,pid:*mut u32)->u32;
    fn GetKeyboardLayout(thread:u32)->Handle;
    fn GetKeyboardLayoutList(count:i32,list:*mut Handle)->i32;
    fn PostMessageW(window:Handle,msg:u32,w:usize,l:isize)->i32;
}

fn next_layout(list:&[Handle],current:Handle)->Option<Handle>{
    if list.len()<2 {return None}
    let i=list.iter().position(|&x| x==current)?;
    Some(list[(i+1)%list.len()])
}

fn switch(){
    // Read the foreground input queue, never this utility's own layout.
    unsafe {
        let mut gui:Gui=zeroed();
        gui.size=size_of::<Gui>() as u32;
        if GetGUIThreadInfo(0,&mut gui)==0 {return}
        let target=if gui.focus!=0 {gui.focus} else {gui.active};
        if target==0 {return}
        let thread=GetWindowThreadProcessId(target,std::ptr::null_mut());
        if thread==0 {return}
        let count=GetKeyboardLayoutList(0,std::ptr::null_mut());
        if count<2 {return}
        let mut layouts=vec![0;count as usize];
        if GetKeyboardLayoutList(count,layouts.as_mut_ptr())!=count {return}
        if let Some(next)=next_layout(&layouts,GetKeyboardLayout(thread)){
            const WM_INPUTLANGCHANGEREQUEST:u32=0x50;
            const INPUTLANGCHANGE_FORWARD:usize=2;
            PostMessageW(target,WM_INPUTLANGCHANGEREQUEST,INPUTLANGCHANGE_FORWARD,next);
        }
    }
}

thread_local! { static HELD:Cell<bool>=const {Cell::new(false)}; }
#[derive(Debug,PartialEq)]
enum Action { Pass, Suppress, Switch }

fn action(held:&Cell<bool>,vk:u32,flags:u32)->Action{
    const VK_CAPITAL:u32=0x14;
    const INJECTED:u32=0x10;
    const UP:u32=0x80;
    if vk!=VK_CAPITAL || flags&INJECTED!=0 {return Action::Pass}
    let down=flags&UP==0;
    let was_down=held.replace(down);
    if down && !was_down {Action::Switch} else {Action::Suppress}
}

unsafe extern "system" fn hook(code:i32,w:usize,l:isize)->isize{
    if code==0 {
        // HC_ACTION supplies a KBDLLHOOKSTRUCT valid during this callback.
        let key=unsafe {&*(l as *const Key)};
        match HELD.with(|held|action(held,key.vk,key.flags)){
            Action::Switch=>{switch();return 1},
            Action::Suppress=>return 1,
            Action::Pass=>{}
        }
    }
    unsafe {CallNextHookEx(0,code,w,l)}
}

fn main(){
    let name:Vec<u16>="Local\\CapsLayout-91d22b34-4d13-48fb-9357-421ab899a23c\0".encode_utf16().collect();
    unsafe {
        // Keep the handle open for the process lifetime.
        if CreateMutexW(0,0,name.as_ptr())==0 {std::process::exit(1)}
        if GetLastError()==183 {return}
        const WH_KEYBOARD_LL:i32=13;
        let h=SetWindowsHookExW(WH_KEYBOARD_LL,hook,GetModuleHandleW(null()),0);
        if h==0 {std::process::exit(2)}
        let mut msg:Msg=zeroed();
        // Windows delivers low-level hook callbacks on this thread.
        loop {
            let result=GetMessageW(&mut msg,0,0,0);
            if result<=0 {
                UnhookWindowsHookEx(h);
                if result<0 {std::process::exit(3)}
                return
            }
        }
    }
}

#[cfg(test)]
mod tests{
    use super::{*,Action::*};
    #[test]
    fn repeat_and_release(){
        let state=Cell::new(false);
        assert_eq!(action(&state,20,0),Switch);
        for _ in 0..100 {assert_eq!(action(&state,20,0),Suppress)}
        assert_eq!(action(&state,20,128),Suppress);
        assert_eq!(action(&state,20,0),Switch);
    }
    #[test]
    fn unrelated_input(){
        let state=Cell::new(true);
        for vk in 0..256 {
            if vk!=20 {assert_eq!(action(&state,vk,128),Pass)}
        }
        assert_eq!(action(&state,20,144),Pass);
        assert!(state.get());
    }
    #[test]
    fn layouts(){
        assert_eq!(next_layout(&[5,7,9],7),Some(9));
        assert_eq!(next_layout(&[5,7,9],9),Some(5));
        assert_eq!(next_layout(&[5,7],9),None);
        assert_eq!(next_layout(&[5],5),None);
        assert_eq!(next_layout(&[],5),None);
    }
}
