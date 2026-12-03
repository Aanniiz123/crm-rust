--five pretends leads
insert into leads (id, name, email, phone, company, source, stage, status) values
(1, 'John Doe', 'john.doe@example.com', '123-456-7890', 'Example Corp', 'website', 'new', 'active'),
(2, 'Jane Smith', 'jane.smith@example.com', '098-765-4321', 'Another Corp', 'referral', 'contacted', 'active'),
(3, 'Bob Johnson', 'bob.johnson@example.com', '555-1234', 'Yet Another Corp', 'social_media', 'qualified', 'active'),
(4, 'Alice Williams', 'alice.williams@example.com', '555-5678', 'One More Corp', 'advertisement', 'lost', 'inactive'),
(5, 'Charlie Brown', 'charlie.brown@example.com', '555-9012', 'Final Corp', 'other', 'new', 'active');

-- three pretend customers
insert into customers (id, name, email, phone, note, company) values
(1, 'Acme Inc.', 'info@acme.com', '123-456-7890', 'A great company', 'Acme Inc.'),
(2, 'Globex Corporation', 'info@globex.com', '098-765-4321', 'A great company', 'Globex Corporation'),
(3, 'Initech', 'info@initech.com', '555-1234', 'A great company', 'Initech');

--nine deals spread over the last 6 month, so the chart can show some data

insert into deals (id, name, customer_id, amount, stage, expected_close) values
(1, 'Deal 1', 1, 1000.00, 'new', now() - interval '6 months'),
(2, 'Deal 2', 1, 2000.00, 'proposal', now() - interval '5 months'),
(3, 'Deal 3', 2, 1500.00, 'negotiation', now() - interval '4 months'),
(4, 'Deal 4', 2, 2500.00, 'won', now() - interval '3 months'),
(5, 'Deal 5', 3, 3000.00, 'qualified', now() - interval '2 months'),
(6, 'Deal 6', 3, 3500.00, 'lost', now() - interval '1 month'),
(7, 'Deal 7', 1, 4000.00, 'new', now()),
(8, 'Deal 8', 2, 4500.00, 'proposal', now()),
(9, 'Deal 9', 3, 5000.00, 'negotiation', now());

--five activaies: two calls, two meetings, one email
insert into activities (id, title, related_to, activity_type, due_at, status, notes, created_by) values
(1, 'Call with John Doe', 'lead', 'call', now() + interval '1 day', 'pending', 'Discuss project requirements', NULL),
(2, 'Meeting with Jane Smith', 'lead', 'meeting', now() + interval '2 days', 'pending', 'Present proposal', NULL),
(3, 'Email to Bob Johnson', 'customer', 'email', now() + interval '3 days', 'pending', 'Follow up on contract', NULL),
(4, 'Call with Alice Williams', 'deal', 'call', now() + interval '4 days', 'pending', 'Negotiate terms', NULL),
(5, 'Meeting with Charlie Brown', 'deal', 'meeting', now() + interval '5 days', 'pending', 'Finalize agreement', NULL);

