//! Topics separated by levels (/)
//! Level can be empty (//)
//! Every topic name/filter must be nonempty
//! # = multi-level wildcard, must be last
//! + = single-level wildcard, can be anywhere, multiple times
//! topics starting with $ are reserved for server stuff
//! + and # don't match $
//! topics are case-sensitive
//! topic names/filters are UTF8, must not include NULL, have at most 65k length
//!
//! subscriptions => at most one non-shared subscription per topic filter
//! $share/ => shared subscription topic
//!
//! Request/Response topic mechanism => correlation data copied
