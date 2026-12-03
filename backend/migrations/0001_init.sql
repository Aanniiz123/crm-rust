
--0001_init.sql




create table Users (
    id BIGINT primary key,
    name TEXT not null,
    username varchar(255) not null unique,
    email varchar(255) not null unique,
    password_hash varchar(255) not null,
    role varchar(255) not null DEFAULT 'member' CHECK (role in ('admin', 'member')),
    created_at timestamptz not null default now(),
);


create table leads (
    id BIGINT primary key,
    name TEXT not null,
    email varchar(255) unique default "",
    phone varchar(255) unique default "",
    company varchar(255) default "",
    source varchar(255) not null default 'website' CHECK (source in ('website', 'referral', 'social_media', 'advertisement', 'other')),
    stage varchar(255) not null DEFAULT 'new' CHECK (stage in ('new', 'contacted', 'qualified', 'lost')),
    status varchar(255) not null DEFAULT 'active' CHECK (status in ('active', 'inactive')),
    created_at timestamptz not null default now(),
);

create table customers (
    id BIGINT primary key,
    name TEXT not null,
    email varchar(255) unique default "",
    phone varchar(255) unique default "",
    note TEXT not null default "",
    company varchar(255) default "",
    created_at timestamptz not null default now(),
);

create table deals (
    id BIGINT primary key,
    name TEXT not null,
    customer_id BIGINT not null references customers(id) on delete set null,
    amount double precision not null default 0.00 check (amount >= 0),
    stage varchar(255) not null DEFAULT 'new' CHECK (stage in ('new', 'proposal', 'negotiation', 'won', 'qualified', 'lost')),
    expected_close date not null default now(),
    created_at timestamptz not null default now(),
);

create table activities (
    id BIGINT primary key,
    title TEXT not null,
    related_to varchar(255) not null CHECK (related_to in ('lead', 'customer', 'deal')),
    activity_type varchar(255) not null default 'call' CHECK (activity_type in ('call', 'meeting', 'email', 'task')),
    due_at date not null default now(),
    status varchar(255) not null default 'pending' CHECK (status in ('pending', 'completed', 'canceled')),
    notes TEXT not null default "",
    created_by BIGINT references Users(id) on delete set null,
    created_at timestamptz not null default now(),
)


create table report(
    id BIGINT primary key,
    title TEXT not null,
    date_from date not null default now(),
    date_to date not null default now(),
    format varchar(255) not null default 'pdf' CHECK (format in ('pdf', 'csv', 'xlsx')),
    created_by BIGINT references Users(id) on delete set null,
    created_at timestamptz not null default now(),
    check (date_from <= date_to)
)


create index idx_leads_created_at on leads(created_at);

-- often filter deals by stage
create index idx_deals_stage on deals(stage);

--often find customers deals
create index idx_deals_customer_id on deals(customer_id);

--oftern sort activities by due date
create index idx_activities_due_at on activities(due_at);