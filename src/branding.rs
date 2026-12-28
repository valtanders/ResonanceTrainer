//! Original product identity and About panel. No engine access or network request
//! until the user explicitly follows a link or requests a version check.
use crate::{i18n::{tr,Language},profile,theme as t};
use eframe::egui;

pub const APP_NAME:&str="Resonance Trainer";
pub const VERSION:&str=env!("CARGO_PKG_VERSION");
pub const LICENSE_ID:&str=env!("CARGO_PKG_LICENSE");
pub const REPOSITORY:&str="https://github.com/valtanders/ResonanceTrainer";
pub const RELEASES:&str="https://github.com/valtanders/ResonanceTrainer/releases";
pub const ISSUES:&str="https://github.com/valtanders/ResonanceTrainer/issues";
const ICON_SIZE:u32=256;
const ICON_RGBA:&[u8;256*256*4]=include_bytes!("../assets/resonance.rgba");

pub fn window_icon()->egui::IconData{
    egui::IconData{rgba:ICON_RGBA.to_vec(),width:ICON_SIZE,height:ICON_SIZE}
}
pub fn source_url()->String{format!("{REPOSITORY}/tree/v{VERSION}")}
pub fn license_url()->String{format!("{REPOSITORY}/blob/v{VERSION}/LICENSE")}
pub fn texture(ctx:&egui::Context)->egui::TextureHandle{
    ctx.load_texture("resonance_brand_icon",
        egui::ColorImage::from_rgba_unmultiplied([ICON_SIZE as usize,ICON_SIZE as usize],ICON_RGBA),
        egui::TextureOptions::LINEAR)
}

pub fn about(ctx:&egui::Context,lang:Language,open:&mut bool,icon:&egui::TextureHandle,updates:&mut crate::update_ui::UpdateChecker){
    if !*open{return;}
    let mut close=false;
    egui::Window::new(tr(lang,"Acerca de"))
        .id(egui::Id::new("about_resonance"))
        .anchor(egui::Align2::CENTER_CENTER,egui::Vec2::ZERO)
        .default_width(360.0)
        .collapsible(false)
        .resizable(false)
        .open(open)
        .show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.image((icon.id(),egui::vec2(52.0,52.0)));
                ui.vertical(|ui|{
                    ui.label(egui::RichText::new(APP_NAME).color(t::GOLD).strong().size(20.0));
                    t::muted(ui,format!("v{VERSION} · Rust · Windows x64"));
                });
            });
            ui.separator();
            ui.label(tr(lang,"Trainer externo para FINAL FANTASY RESONANCE."));
            ui.label(format!("Steam · Build {}",profile::BUILD));
            ui.label(tr(lang,"Proyecto independiente, no afiliado a Square Enix ni a Valve."));
            ui.label(tr(lang,"Usá una copia del guardado y únicamente en tu partida local."));
            ui.separator();
            ui.hyperlink_to(tr(lang,"Repositorio en GitHub"),REPOSITORY);
            ui.hyperlink_to(tr(lang,"Versiones y descargas"),RELEASES);
            ui.hyperlink_to(tr(lang,"Código fuente de esta versión"),source_url());
            ui.horizontal_wrapped(|ui|{
                ui.label(tr(lang,"Licencia:"));
                ui.hyperlink_to(LICENSE_ID,license_url());
            });
            ui.hyperlink_to(tr(lang,"Reportar un problema"),ISSUES);
            ui.separator();
            updates.show(ui,lang);
            ui.separator();
            if ui.button(tr(lang,"Cerrar")).clicked(){close=true;}
        });
    if close{*open=false;}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn icon_has_expected_rgba_dimensions_and_transparency(){
        let icon=window_icon();
        assert_eq!((icon.width,icon.height),(256,256));
        assert_eq!(icon.rgba.len(),256*256*4);
        assert!(icon.rgba.chunks_exact(4).any(|p|p[3]==0));
        assert!(icon.rgba.chunks_exact(4).any(|p|p[3]==255));
    }
    #[test]
    fn about_links_use_repository_https(){
        for url in [REPOSITORY,RELEASES,ISSUES]{
            assert!(url.starts_with("https://github.com/valtanders/ResonanceTrainer"));
        }
        assert_eq!(VERSION,env!("CARGO_PKG_VERSION"));
        assert_eq!(LICENSE_ID,"GPL-3.0-only");
        assert_eq!(source_url(),format!("{REPOSITORY}/tree/v{VERSION}"));
        assert_eq!(license_url(),format!("{REPOSITORY}/blob/v{VERSION}/LICENSE"));
    }
}
