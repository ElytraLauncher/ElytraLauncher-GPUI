use super::*;

impl Shell {
    pub(super) fn command_search_field(
        &self,
        def: &CommandDef,
        field: &CommandField,
        options: Vec<ComboboxOption>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = format!("{}:{}", def.id, field.key);
        let Some(input) = self.tools.command_inputs.get(&key) else {
            return div().into_any_element();
        };
        let id = format!("command-search-{key}");
        let selected = self.tools.command_selects.get(&key).cloned();
        let pick_key = key.clone();
        let shell = cx.entity();
        let select = Combobox::new(
            SharedString::from(id),
            input,
            options,
            selected.map(Into::into),
        )
        .allow_custom(field.kind == FieldKind::Search)
        .empty_label(t!("tools.search.empty").to_string())
        .on_pick(move |value, _window, cx| {
            shell.update(cx, |this, cx| {
                this.tools
                    .command_selects
                    .insert(pick_key.clone(), value.to_string());
                cx.notify();
            });
        });
        div()
            .flex_1()
            .min_w(px(0.))
            .max_w(px(size::FIELD_MAX_W_XL))
            .child(select)
            .into_any_element()
    }
}
