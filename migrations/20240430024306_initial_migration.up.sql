create type enum_person_sex as enum('m','f');

create type enum_education_recipient_relation as enum('patient_only','parent','spouse','child','other');
create type enum_education_language as enum('only','traditional','foreign');
create type enum_education_method as enum('verbal','demo','written','other');
create type enum_education_recipient_education as enum('preschool','elementary','junior_high','senior_high','diploma','bachelor','master','doctorate','other');
create type enum_education_recipient_living_place as enum('home','parent','spouse','offspring','other');
create type enum_education_recipient_religion as enum('islam','catholic','christian','hindu','budha','konghuchu','other');
create type enum_education_media as enum('none','leaflet','audio_visual','flip_sheet','other');

create table person(
  id serial,
  
  identity_number text not null,
  name text not null,
  sex enum_person_sex not null,
  birthdate date not null,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),

  constraint pk__person PRIMARY KEY(id),
  constraint uq__person__identity_number unique(identity_number)
);

create table users (
  id serial,
  username text not null,
  email text not null,
  hashed_password text not null,

  new_user bool,

  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  
  person_id int,

  CONSTRAINT pk__users PRIMARY KEY (id),
  CONSTRAINT uq__users__username UNIQUE (username),
  CONSTRAINT uq__users__email UNIQUE (email),
  CONSTRAINT uq__users__person_id UNIQUE (person_id),
  CONSTRAINT fk__users__person FOREIGN KEY (person_id)
    REFERENCES person(id)
);

CREATE TABLE roles (
  id TEXT,
  name TEXT,

  constraint pk__roles PRIMARY KEY(id)
);

CREATE TABLE user_role(
  user_id int,
  role_id text,

  constraint pk__user_role PRIMARY KEY (user_id,role_id),
  constraint fk__user_role__users FOREIGN KEY(user_id) REFERENCES users(id),
  constraint fk__user_role__roles FOREIGN KEY(role_id) REFERENCES roles(id)
);

CREATE TABLE permissions (
  id TEXT,
  name TEXT,

  constraint pk__permissions PRIMARY KEY(id)
);

CREATE TABLE user_permisssion(
  user_id int,
  permission_id text,

  constraint pk__user_permission PRIMARY KEY (user_id,permission_id),
  constraint fk__user_permission__users FOREIGN KEY(user_id) REFERENCES users(id),
  constraint fk__user_permission__permisssions FOREIGN KEY(permission_id) REFERENCES permissions(id)
);

CREATE TABLE role_permisssion(
  role_id text,
  permission_id text,

  constraint pk__role_permission PRIMARY KEY (role_id,permission_id),
  constraint fk__role_permission__roles FOREIGN KEY(role_id) REFERENCES roles(id),
  constraint fk__role_permission__permisssions FOREIGN KEY(permission_id) REFERENCES permissions(id)
);

create table department(
  id serial,
  code text,
  name text,

  constraint pk__department primary key (id),
  constraint uq__department__code unique (code)
);

create table employee(
  person_id int not null,
  code text not null,
  department_id int,
  supervisor_id int default null,

  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  
  constraint pk__employee PRIMARY KEY(person_id),
  constraint uq__employee__code unique(code),
  constraint fk__employee__department FOREIGN KEY(department_id) REFERENCES department(id),
  constraint fk__employee__employee__supervisor FOREIGN KEY(supervisor_id) REFERENCES employee(person_id)
);

create view employee_dep as 
select 
  e.person_id as person_id,
  e.code as code,
  e.department_id as department_id,
  d.code as department_code,
  d.name as department_name,
  p.name as name,
  p.sex as sex,

  e.created_at as created_at,
  e.updated_at as updated_at
from employee e 
inner join department d on d.id = e.department_id
inner join person p on p.id = e.person_id;

CREATE TABLE patient(
  person_id int not null,

  code TEXT NOT NULL,
  registered_at TIMESTAMP WITH TIME ZONE,
  created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
  CONSTRAINT pk__patient PRIMARY KEY(person_id),
  CONSTRAINT uq__patient__code UNIQUE(code),
  CONSTRAINT fk__patient__person FOREIGN KEY (person_id)
    REFERENCES person(id)
);

CREATE TABLE medical_checkup(
  id SERIAL,
  code TEXT NOT NULL,
  patient_id INT NOT NULL,
  registered_at TIMESTAMP WITH TIME ZONE NOT NULL,
  created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
  CONSTRAINT pk__medical_checkup PRIMARY KEY (id),
  CONSTRAINT uq__medical_checkup_code UNIQUE (code),
  CONSTRAINT fk__medical_checkup__patient FOREIGN KEY (patient_id)
    REFERENCES patient(person_id)
);

create table education_initial_study(
  medical_checkup_id INT NOT NULL,

  taken_at TIMESTAMP WITH TIME ZONE NOT NULL,
  educator_id INT NOT NULL,

  recipient_patient BOOL NOT NULL,
  recipient_relation enum_education_recipient_relation NOT NULL,
  recipient_other_relation TEXT,
  recipient_name TEXT,

  education_acceptance BOOL NOT NULL,
  rejection_reason TEXT,

  education_method enum_education_method NOT NULL,
  other_education_method TEXT,

  recipient_education enum_education_recipient_education NOT NULL,
  other_recipient_education TEXT,

  recipient_language_nation BOOL NOT NULL,
  recipient_language_other enum_education_language NOT NULL,
  recipient_language_name TEXT,

  living_place enum_education_recipient_living_place NOT NULL,
  other_living_place TEXT,

  religion enum_education_recipient_religion NOT NULL,
  other_religion TEXT,

  religion_value TEXT,

  literature_ability TEXT NOT NULL,
  need_translator BOOL NOT NULL,

  need_interpreter BOOL NOT NULL,

  difficulty TEXT[],
  requirement TEXT[],

  CONSTRAINT pk__education_initial_study PRIMARY KEY (medical_checkup_id),
  CONSTRAINT uq__education_initial_study UNIQUE (medical_checkup_id),
  CONSTRAINT fk__education_initial_study__medical_checkup FOREIGN KEY (medical_checkup_id)
    REFERENCES medical_checkup(id),
  CONSTRAINT fk__education_initial_study__employee__educator FOREIGN KEY (educator_id)
    REFERENCES employee(person_id)
);

create table mc_education(
  id SERIAL,
  taken_at TIMESTAMP WITH TIME ZONE NOT NULL,
  medical_checkup_id INT NOT NULL,
  educator_id INT NOT NULL,
  recipient_patient BOOL NOT NULL,
  recipient_relation enum_education_recipient_relation NOT NULL,
  recipient_other_relation TEXT,
  recipient_name TEXT,
  method enum_education_method NOT NULL,
  other_method TEXT,
  topic TEXT NOT NULL,
  description TEXT NOT NULL,
  media enum_education_media NOT NULL, 
  other_media TEXT,
  media_code TEXT,
  difficulty TEXT[],
  requirement TEXT[],

  verified_by_id INT,
  verified_at TIMESTAMP WITH TIME ZONE,

  signature_media_id int,
  
  CONSTRAINT pk__mc_education PRIMARY KEY (id),
  CONSTRAINT fk__mc_education__medical_record FOREIGN KEY(medical_checkup_id) REFERENCES medical_checkup(id) ON DELETE CASCADE,
  CONSTRAINT fk__mc_education__employee__educator FOREIGN KEY(educator_id) REFERENCES employee(person_id) ON DELETE CASCADE,
  CONSTRAINT fk__mc_education__employee__verifier FOREIGN KEY(verified_by_id) REFERENCES employee(person_id) ON DELETE CASCADE
);

create table mc_education_template(
  id SERIAL,
  title TEXT NOT NULL,
  topic TEXT NOT NULL,
  description TEXT NOT NULL,
  method enum_education_method NOT NULL,
  other_method TEXT,
  media enum_education_media NOT NULL, 
  other_media TEXT,
  media_code TEXT,

  CONSTRAINT pk__mc_education_template PRIMARY KEY (id)
);

create table temp_media(
  id SERIAL ,
  filename text not null,
  mime_type text not null,
  size int not null,

  expired_at timestamp with time zone not null,

  uri text not null,
  media_name text not null,
  media_type text not null,

  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  deleted_at timestamp with time zone,

  constraint pk__temporary_media PRIMARY KEY(id),
  constraint uq__temporary_media__filename UNIQUE (filename)
);

create table media(
  id SERIAL ,
  filename text not null,
  mime_type text not null,
  size int not null,

  uri text not null,

  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  deleted_at timestamp with time zone,

  constraint pk__media PRIMARY KEY(id),
  constraint uq__media UNIQUE (filename)
);

create table media_upload_url(
  id text not null,
  media_type text not null,
  session_id text not null,

  request_url text not null,
  media_name text not null,
  used_at timestamp with time zone
);


insert into department(id,code,name) values (1,'UNK','Unknown');
insert into roles(id,name) values ('adm','Admin');
insert into roles(id,name) values ('emp','Pegawai');
insert into roles(id,name) values ('pat','Pasien');
insert into roles(id,name) values ('new_user','User Baru');

ALTER TABLE mc_education ADD CONSTRAINT fk__mc_education__media__signature FOREIGN KEY (signature_media_id) REFERENCES media(id) ON DELETE SET NULL;

create table employee_mapping_request (
  user_id int not null,
  employee_id int not null,
  requested_at timestamp with time zone default now(),
  request_token text not null,
  accepted bool,
  validated_at timestamp with time zone,
  validated_by_id int,


  constraint pk__employee_mapping_request primary key (user_id),
  constraint uq__employee_mapping_request unique (user_id,employee_id),
  constraint fk__employee_mapping_request__users FOREIGN KEY(user_id) REFERENCES users(id) on delete cascade,
  constraint fk__employee_mapping_request__employee FOREIGN KEY(employee_id) REFERENCES employee(person_id) on delete cascade,
  constraint fk__employee_mapping_request__users__validated_by_id FOREIGN KEY(validated_by_id) REFERENCES users(id) on delete cascade
);
