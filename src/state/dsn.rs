use super::connection::ConnectForm;

impl ConnectForm {
    pub fn build_dsn(&self) -> String {
        match self.db_type {
            1 => self.build_mysql_dsn(),
            2 => self.build_sqlite_dsn(),
            _ => self.build_pg_dsn(),
        }
    }

    pub(super) fn build_pg_dsn(&self) -> String {
        let host = &self.fields[0].value;
        let port = &self.fields[1].value;
        let db = &self.fields[2].value;
        let user = &self.fields[3].value;
        let pass = &self.fields[4].value;

        let mut dsn = String::from("postgresql://");

        let has_user = !user.is_empty();
        let has_pass = !pass.is_empty();

        if has_user || has_pass {
            dsn.push_str(user);
            if has_pass {
                dsn.push(':');
                dsn.push_str(pass);
            }
            dsn.push('@');
        }

        dsn.push_str(host);
        if !port.is_empty() {
            dsn.push(':');
            dsn.push_str(port);
        }
        if !db.is_empty() {
            dsn.push('/');
            dsn.push_str(db);
        }
        let ssl_mode = Self::SSL_MODES[self.ssl_mode];
        dsn.push_str(&format!("?sslmode={}", ssl_mode));
        dsn
    }

    pub(super) fn build_mysql_dsn(&self) -> String {
        let host = &self.fields[0].value;
        let port = &self.fields[1].value;
        let db = &self.fields[2].value;
        let user = &self.fields[3].value;
        let pass = &self.fields[4].value;

        let mut dsn = String::from("mysql://");

        let has_user = !user.is_empty();
        let has_pass = !pass.is_empty();

        if has_user || has_pass {
            dsn.push_str(if has_user { user } else { "root" });
            if has_pass {
                dsn.push(':');
                dsn.push_str(pass);
            }
            dsn.push('@');
        }

        dsn.push_str(host);
        if !port.is_empty() {
            dsn.push(':');
            dsn.push_str(port);
        }
        if !db.is_empty() {
            dsn.push('/');
            dsn.push_str(db);
        }
        dsn
    }

    pub(super) fn build_sqlite_dsn(&self) -> String {
        let path = &self.fields[0].value;
        format!("sqlite://{path}")
    }

    pub fn masked_dsn(&self) -> String {
        match self.db_type {
            1 => self.masked_mysql_dsn(),
            2 => self.masked_sqlite_dsn(),
            _ => self.masked_pg_dsn(),
        }
    }

    pub(super) fn masked_pg_dsn(&self) -> String {
        let host = &self.fields[0].value;
        let port = &self.fields[1].value;
        let db = &self.fields[2].value;
        let user = &self.fields[3].value;
        let pass = &self.fields[4].value;

        let mut dsn = String::from("postgresql://");

        let has_auth = !user.is_empty() || !pass.is_empty();
        if has_auth {
            dsn.push_str(user);
            if !pass.is_empty() {
                dsn.push_str(":***");
            }
            dsn.push('@');
        }

        dsn.push_str(host);
        if !port.is_empty() {
            dsn.push(':');
            dsn.push_str(port);
        }
        if !db.is_empty() {
            dsn.push('/');
            dsn.push_str(db);
        }
        let ssl_mode = Self::SSL_MODES[self.ssl_mode];
        dsn.push_str(&format!("?sslmode={}", ssl_mode));
        dsn
    }

    pub(super) fn masked_mysql_dsn(&self) -> String {
        let host = &self.fields[0].value;
        let port = &self.fields[1].value;
        let db = &self.fields[2].value;
        let user = &self.fields[3].value;
        let pass = &self.fields[4].value;

        let mut dsn = String::from("mysql://");

        let has_auth = !user.is_empty() || !pass.is_empty();
        if has_auth {
            dsn.push_str(if user.is_empty() { "root" } else { user });
            if !pass.is_empty() {
                dsn.push_str(":***");
            }
            dsn.push('@');
        }

        dsn.push_str(host);
        if !port.is_empty() {
            dsn.push(':');
            dsn.push_str(port);
        }
        if !db.is_empty() {
            dsn.push('/');
            dsn.push_str(db);
        }
        dsn
    }

    pub(super) fn masked_sqlite_dsn(&self) -> String {
        let path = &self.fields[0].value;
        format!("sqlite://{path}")
    }
}
