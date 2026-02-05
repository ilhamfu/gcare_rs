create table devices (
  id text not null,
  name text,
  user_agent text,
  ip_address text,

  constraint pk__devices PRIMARY KEY(id)
);

create table sessions (
  id text not null,
  user_id int,
  device_id text not null,
  expired_at timestamp with time zone,
  issued_at timestamp with time zone not null,
  invalidated_at timestamp with time zone,
  payload json,

  constraint pk__sessions_id PRIMARY KEY(id),
  constraint fk__sessions__users FOREIGN KEY(user_id) REFERENCES users(id),
  constraint fk__sessions__devices FOREIGN KEY(device_id) REFERENCES devices(id)
);

alter table media_upload_url add constraint fk__sessions__media_upload_url foreign key (session_id) references sessions(id) on delete cascade;
