// Identidad visual propia; no usa imágenes ni activos del juego.
use eframe::egui;
use egui::{Color32, Stroke};

pub const BACKGROUND:Color32=Color32::from_rgb(12,18,29);
pub const PANEL:Color32=Color32::from_rgb(19,29,44);
pub const SURFACE:Color32=Color32::from_rgb(24,37,54);
pub const BORDER:Color32=Color32::from_rgb(46,64,83);
pub const RAIL:Color32=Color32::from_rgb(64,86,110);
pub const TEXT:Color32=Color32::from_rgb(232,238,247);
pub const MUTED:Color32=Color32::from_rgb(154,173,194);
pub const GOLD:Color32=Color32::from_rgb(232,193,118);
pub const GOLD_DARK:Color32=Color32::from_rgb(54,42,23);
pub const CYAN:Color32=Color32::from_rgb(117,204,232);
pub const GREEN:Color32=Color32::from_rgb(106,222,167);
pub const AMBER:Color32=Color32::from_rgb(255,202,112);
pub const RED:Color32=Color32::from_rgb(250,150,159);

pub fn install(ctx:&egui::Context){
    let mut style=(*ctx.style()).clone();
    style.spacing.item_spacing=egui::vec2(9.0,7.0);
    style.spacing.button_padding=egui::vec2(11.0,7.0);
    style.spacing.interact_size=egui::vec2(36.0,26.0);
    let mut visuals=egui::Visuals::dark();
    visuals.panel_fill=BACKGROUND;
    visuals.window_fill=PANEL;
    visuals.faint_bg_color=SURFACE;
    visuals.extreme_bg_color=BACKGROUND;
    visuals.override_text_color=Some(TEXT);
    visuals.widgets.inactive.bg_fill=SURFACE;
    visuals.widgets.inactive.weak_bg_fill=SURFACE;
    visuals.widgets.inactive.bg_stroke=Stroke::new(1.0_f32,BORDER);
    visuals.widgets.hovered.bg_fill=Color32::from_rgb(39,57,76);
    visuals.widgets.hovered.weak_bg_fill=visuals.widgets.hovered.bg_fill;
    visuals.widgets.hovered.bg_stroke=Stroke::new(1.0_f32,CYAN);
    visuals.widgets.active.bg_fill=Color32::from_rgb(45,71,94);
    visuals.widgets.active.weak_bg_fill=visuals.widgets.active.bg_fill;
    visuals.widgets.active.bg_stroke=Stroke::new(1.0_f32,CYAN);
    visuals.selection.bg_fill=Color32::from_rgb(41,69,90);
    visuals.selection.stroke=Stroke::new(1.0_f32,CYAN);
    style.visuals=visuals;
    ctx.set_style(style);
}
pub fn panel()->egui::Frame{
    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0_f32,BORDER))
        .corner_radius(10).inner_margin(egui::Margin::same(12))
}
pub fn subtle()->egui::Frame{
    egui::Frame::new().fill(SURFACE).stroke(Stroke::new(1.0_f32,BORDER))
        .corner_radius(7).inner_margin(egui::Margin::same(9))
}
pub fn primary(text:&str)->egui::Button<'_>{
    egui::Button::new(egui::RichText::new(text).color(GOLD_DARK).strong())
        .fill(GOLD).stroke(Stroke::NONE)
}
pub fn danger(text:&str)->egui::Button<'_>{
    egui::Button::new(egui::RichText::new(text).color(RED).strong())
        .fill(Color32::from_rgb(48,29,41)).stroke(Stroke::new(1.0_f32,Color32::from_rgb(123,61,77)))
}
pub fn muted(ui:&mut egui::Ui,text:impl Into<String>){
    ui.label(egui::RichText::new(text.into()).color(MUTED).size(11.5));
}
pub fn status(ui:&mut egui::Ui,text:impl Into<String>,color:Color32){
    // Dibujo nativo: no depende de que la fuente contenga un glifo de círculo.
    // Mantener una fila compacta, incluso dentro de un panel horizontal.
    let size=egui::vec2(ui.available_width().max(0.0),14.0);
    ui.allocate_ui_with_layout(size,egui::Layout::left_to_right(egui::Align::Center),|ui|{
        ui.spacing_mut().item_spacing.x=4.0;
        let (rect,_)=ui.allocate_exact_size(egui::vec2(8.0,12.0),egui::Sense::hover());
        ui.painter().circle_filled(rect.center(),3.0_f32,color);
        ui.label(egui::RichText::new(text.into()).color(color).strong().size(12.0));
    });
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn status_paints_native_circles_in_each_state_color(){
        let ctx=egui::Context::default();
        install(&ctx);
        let input=egui::RawInput{
            screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(480.0,320.0))),
            ..Default::default()
        };
        let output=ctx.run(input,|ctx|{
            egui::CentralPanel::default().show(ctx,|ui|{
                status(ui,"Juego verificado",GREEN);
                status(ui,"Normal ×1",MUTED);
                status(ui,"Pending ×5",AMBER);
                ui.horizontal_wrapped(|ui|{
                    ui.label("Atajos globales");
                    status(ui,"6/6 disponibles",CYAN);
                });
            });
        });
        for color in [GREEN,MUTED,AMBER,CYAN]{
            assert!(output.shapes.iter().any(|clipped|matches!(
                &clipped.shape,
                egui::epaint::Shape::Circle(circle) if circle.fill==color&&circle.radius==3.0_f32
            )),"No se dibujó el indicador de estado: {color:?}");
        }
    }
}
