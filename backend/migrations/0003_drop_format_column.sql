--reports are export only in the csv so we can drop the format column
alter table report drop column format;