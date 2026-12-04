use super::*;

impl Shell {
    pub(crate) fn close_account_menus(&mut self, cx: &mut Context<Self>) {
        if self.accounts.accounts_open || self.accounts.edit_open || self.accounts.ext_roles_open {
            self.accounts.accounts_open = false;
            self.accounts.edit_open = false;
            self.accounts.ext_roles_open = false;
            cx.notify();
        }
    }
}
