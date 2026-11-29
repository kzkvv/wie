use jvm::{ClassInstanceRef, JavaChar, Jvm, Result as JvmResult};
use jvm_class_proto::{java_class, java_methods};
use rustjava_runtime::classes::java::lang::String;

use wie_jvm_support::WieJvmContext;
use wie_midp::classes::{
    javax::microedition::lcdui::{Displayable as MidpDisplayable, Image},
    net::wie::{KeyboardEventType, MIDPKeyCode},
};

const FORM: &str = "com/siemens/mp/lcdui/Form";
const MIDP_FORM: &str = "javax/microedition/lcdui/Form";
const DISPATCHER: &str = "com/siemens/mp/lcdui/KeyDispatcher";
const DISPATCHER_FIELD: &str = "Lcom/siemens/mp/lcdui/KeyDispatcher;";

#[java_class(name = "com/siemens/mp/lcdui/KeyDispatcher", public, interface, abstract)]
pub struct KeyDispatcher;

#[java_methods]
impl KeyDispatcher {
    #[method(public)]
    async fn key_event(jvm: &Jvm, context: &mut WieJvmContext, this: ClassInstanceRef<Self>, key: i32) -> JvmResult<bool>;
}

#[java_class(name = "com/siemens/mp/lcdui/Form", extends = "javax/microedition/lcdui/Form", public)]
pub struct Form {
    #[field(private)]
    keyDispatcher: ClassInstanceRef<KeyDispatcher>,
}

#[java_methods]
impl Form {
    #[method(constructor, public)]
    async fn init(jvm: &Jvm, _: &mut WieJvmContext, this: ClassInstanceRef<Self>, title: ClassInstanceRef<String>) -> JvmResult<()> {
        jvm.invoke_special(&this, MIDP_FORM, "<init>", "(Ljava/lang/String;)V", (title,)).await
    }

    #[method(public)]
    async fn set_key_dispatcher(
        jvm: &Jvm,
        _: &mut WieJvmContext,
        mut this: ClassInstanceRef<Self>,
        dispatcher: ClassInstanceRef<KeyDispatcher>,
    ) -> JvmResult<()> {
        jvm.put_field(&mut this, FORM, "keyDispatcher", DISPATCHER_FIELD, dispatcher).await
    }

    #[method]
    async fn handle_key_event(jvm: &Jvm, _: &mut WieJvmContext, this: ClassInstanceRef<Self>, event: i32, code: i32) -> JvmResult<()> {
        if matches!(
            KeyboardEventType::from_raw(event),
            Some(KeyboardEventType::KeyPressed | KeyboardEventType::KeyRepeated)
        ) {
            let dispatcher: ClassInstanceRef<KeyDispatcher> = jvm.get_field(&this, FORM, "keyDispatcher", DISPATCHER_FIELD).await?;
            if !dispatcher.is_null() {
                let key = match MIDPKeyCode::from_raw(code) {
                    Some(MIDPKeyCode::LEFT) => -61,
                    Some(MIDPKeyCode::RIGHT) => -62,
                    _ => code,
                };
                let consumed: bool = jvm.invoke_virtual(&dispatcher, DISPATCHER, "keyEvent", "(I)Z", (key,)).await?;
                if consumed {
                    return Ok(());
                }
            }
        }
        jvm.invoke_special(&this, MIDP_FORM, "handleKeyEvent", "(II)V", (event, code)).await
    }
}

#[java_class(name = "com/siemens/mp/lcdui/Command", extends = "javax/microedition/lcdui/Command", public)]
pub struct Command {
    #[field(private)]
    icon: JavaChar,
}

#[java_methods]
impl Command {
    #[method(constructor, public)]
    async fn init(
        jvm: &Jvm,
        context: &mut WieJvmContext,
        this: ClassInstanceRef<Self>,
        label: ClassInstanceRef<String>,
        command_type: i32,
        priority: i32,
        icon: JavaChar,
    ) -> JvmResult<()> {
        Self::init_long(jvm, context, this, label, ClassInstanceRef::new(None), command_type, priority, icon).await
    }

    #[method(constructor, public)]
    async fn init_long(
        jvm: &Jvm,
        _: &mut WieJvmContext,
        mut this: ClassInstanceRef<Self>,
        label: ClassInstanceRef<String>,
        long_label: ClassInstanceRef<String>,
        command_type: i32,
        priority: i32,
        icon: JavaChar,
    ) -> JvmResult<()> {
        let _: () = jvm
            .invoke_special(
                &this,
                "javax/microedition/lcdui/Command",
                "<init>",
                "(Ljava/lang/String;Ljava/lang/String;II)V",
                (label, long_label, command_type, priority),
            )
            .await?;
        jvm.put_field(&mut this, "com/siemens/mp/lcdui/Command", "icon", "C", icon).await
    }
}

#[java_class(name = "com/siemens/mp/lcdui/Displayable", public)]
pub struct Displayable;

#[java_methods]
impl Displayable {
    #[method(public, static)]
    async fn set_headline_icon(_: &Jvm, _: &mut WieJvmContext, _: ClassInstanceRef<MidpDisplayable>, _: ClassInstanceRef<Image>) -> JvmResult<()> {
        // WIE uses text-only MIDP chrome.
        Ok(())
    }
}

#[java_class(name = "com/siemens/mp/resource/Resource", public)]
pub struct Resource;

#[java_methods]
impl Resource {
    #[method(public, static)]
    async fn get_center_key_icon(_: &Jvm, _: &mut WieJvmContext, _: i32) -> JvmResult<JavaChar> {
        Ok(JavaChar::from(0_u16))
    }
}
