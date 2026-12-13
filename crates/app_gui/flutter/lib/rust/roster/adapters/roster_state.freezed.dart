// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'roster_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$LocationFilterDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LocationFilterDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LocationFilterDto()';
}


}

/// @nodoc
class $LocationFilterDtoCopyWith<$Res>  {
$LocationFilterDtoCopyWith(LocationFilterDto _, $Res Function(LocationFilterDto) __);
}


/// Adds pattern-matching-related methods to [LocationFilterDto].
extension LocationFilterDtoPatterns on LocationFilterDto {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( LocationFilterDto_Any value)?  any,TResult Function( LocationFilterDto_Chosen value)?  chosen,required TResult orElse(),}){
final _that = this;
switch (_that) {
case LocationFilterDto_Any() when any != null:
return any(_that);case LocationFilterDto_Chosen() when chosen != null:
return chosen(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( LocationFilterDto_Any value)  any,required TResult Function( LocationFilterDto_Chosen value)  chosen,}){
final _that = this;
switch (_that) {
case LocationFilterDto_Any():
return any(_that);case LocationFilterDto_Chosen():
return chosen(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( LocationFilterDto_Any value)?  any,TResult? Function( LocationFilterDto_Chosen value)?  chosen,}){
final _that = this;
switch (_that) {
case LocationFilterDto_Any() when any != null:
return any(_that);case LocationFilterDto_Chosen() when chosen != null:
return chosen(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  any,TResult Function( List<String> locations)?  chosen,required TResult orElse(),}) {final _that = this;
switch (_that) {
case LocationFilterDto_Any() when any != null:
return any();case LocationFilterDto_Chosen() when chosen != null:
return chosen(_that.locations);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  any,required TResult Function( List<String> locations)  chosen,}) {final _that = this;
switch (_that) {
case LocationFilterDto_Any():
return any();case LocationFilterDto_Chosen():
return chosen(_that.locations);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  any,TResult? Function( List<String> locations)?  chosen,}) {final _that = this;
switch (_that) {
case LocationFilterDto_Any() when any != null:
return any();case LocationFilterDto_Chosen() when chosen != null:
return chosen(_that.locations);case _:
  return null;

}
}

}

/// @nodoc


class LocationFilterDto_Any extends LocationFilterDto {
  const LocationFilterDto_Any(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LocationFilterDto_Any);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LocationFilterDto.any()';
}


}




/// @nodoc


class LocationFilterDto_Chosen extends LocationFilterDto {
  const LocationFilterDto_Chosen({required  List<String> locations}): _locations = locations,super._();
  

 final  List<String> _locations;
 List<String> get locations {
  if (_locations is EqualUnmodifiableListView) return _locations;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_locations);
}


/// Create a copy of LocationFilterDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LocationFilterDto_ChosenCopyWith<LocationFilterDto_Chosen> get copyWith => _$LocationFilterDto_ChosenCopyWithImpl<LocationFilterDto_Chosen>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LocationFilterDto_Chosen&&const DeepCollectionEquality().equals(other.locations, _locations));
}


@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_locations));
}

@override
String toString() {
    return 'LocationFilterDto.chosen(locations: $locations)';
}


}

/// @nodoc
abstract mixin class $LocationFilterDto_ChosenCopyWith<$Res> implements $LocationFilterDtoCopyWith<$Res> {
  factory $LocationFilterDto_ChosenCopyWith(LocationFilterDto_Chosen value, $Res Function(LocationFilterDto_Chosen) _then) = _$LocationFilterDto_ChosenCopyWithImpl;
@useResult
$Res call({
 List<String> locations
});




}
/// @nodoc
class _$LocationFilterDto_ChosenCopyWithImpl<$Res>
    implements $LocationFilterDto_ChosenCopyWith<$Res> {
  _$LocationFilterDto_ChosenCopyWithImpl(this._self, this._then);

  final LocationFilterDto_Chosen _self;
  final $Res Function(LocationFilterDto_Chosen) _then;

/// Create a copy of LocationFilterDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? locations = null,}) {
  return _then(LocationFilterDto_Chosen(
locations: null == locations ? _self._locations : locations // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

/// @nodoc
mixin _$RosterListingDto {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterListingDto);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RosterListingDto()';
}


}

/// @nodoc
class $RosterListingDtoCopyWith<$Res>  {
$RosterListingDtoCopyWith(RosterListingDto _, $Res Function(RosterListingDto) __);
}


/// Adds pattern-matching-related methods to [RosterListingDto].
extension RosterListingDtoPatterns on RosterListingDto {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RosterListingDto_NoStudents value)?  noStudents,TResult Function( RosterListingDto_NoMatches value)?  noMatches,TResult Function( RosterListingDto_Matches value)?  matches,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RosterListingDto_NoStudents() when noStudents != null:
return noStudents(_that);case RosterListingDto_NoMatches() when noMatches != null:
return noMatches(_that);case RosterListingDto_Matches() when matches != null:
return matches(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RosterListingDto_NoStudents value)  noStudents,required TResult Function( RosterListingDto_NoMatches value)  noMatches,required TResult Function( RosterListingDto_Matches value)  matches,}){
final _that = this;
switch (_that) {
case RosterListingDto_NoStudents():
return noStudents(_that);case RosterListingDto_NoMatches():
return noMatches(_that);case RosterListingDto_Matches():
return matches(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RosterListingDto_NoStudents value)?  noStudents,TResult? Function( RosterListingDto_NoMatches value)?  noMatches,TResult? Function( RosterListingDto_Matches value)?  matches,}){
final _that = this;
switch (_that) {
case RosterListingDto_NoStudents() when noStudents != null:
return noStudents(_that);case RosterListingDto_NoMatches() when noMatches != null:
return noMatches(_that);case RosterListingDto_Matches() when matches != null:
return matches(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  noStudents,TResult Function( String? searchedName,  List<String>? chosenLocations)?  noMatches,TResult Function( List<StudentItemDto> students)?  matches,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RosterListingDto_NoStudents() when noStudents != null:
return noStudents();case RosterListingDto_NoMatches() when noMatches != null:
return noMatches(_that.searchedName,_that.chosenLocations);case RosterListingDto_Matches() when matches != null:
return matches(_that.students);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  noStudents,required TResult Function( String? searchedName,  List<String>? chosenLocations)  noMatches,required TResult Function( List<StudentItemDto> students)  matches,}) {final _that = this;
switch (_that) {
case RosterListingDto_NoStudents():
return noStudents();case RosterListingDto_NoMatches():
return noMatches(_that.searchedName,_that.chosenLocations);case RosterListingDto_Matches():
return matches(_that.students);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  noStudents,TResult? Function( String? searchedName,  List<String>? chosenLocations)?  noMatches,TResult? Function( List<StudentItemDto> students)?  matches,}) {final _that = this;
switch (_that) {
case RosterListingDto_NoStudents() when noStudents != null:
return noStudents();case RosterListingDto_NoMatches() when noMatches != null:
return noMatches(_that.searchedName,_that.chosenLocations);case RosterListingDto_Matches() when matches != null:
return matches(_that.students);case _:
  return null;

}
}

}

/// @nodoc


class RosterListingDto_NoStudents extends RosterListingDto {
  const RosterListingDto_NoStudents(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterListingDto_NoStudents);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RosterListingDto.noStudents()';
}


}




/// @nodoc


class RosterListingDto_NoMatches extends RosterListingDto {
  const RosterListingDto_NoMatches({this.searchedName,  List<String>? chosenLocations}): _chosenLocations = chosenLocations,super._();
  

 final  String? searchedName;
 final  List<String>? _chosenLocations;
 List<String>? get chosenLocations {
  final value = _chosenLocations;
  if (value == null) return null;
  if (_chosenLocations is EqualUnmodifiableListView) return _chosenLocations;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(value);
}


/// Create a copy of RosterListingDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RosterListingDto_NoMatchesCopyWith<RosterListingDto_NoMatches> get copyWith => _$RosterListingDto_NoMatchesCopyWithImpl<RosterListingDto_NoMatches>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterListingDto_NoMatches&&(identical(other.searchedName, searchedName) || other.searchedName == searchedName)&&const DeepCollectionEquality().equals(other.chosenLocations, _chosenLocations));
}


@override
int get hashCode {
    return Object.hash(runtimeType,searchedName,const DeepCollectionEquality().hash(_chosenLocations));
}

@override
String toString() {
    return 'RosterListingDto.noMatches(searchedName: $searchedName, chosenLocations: $chosenLocations)';
}


}

/// @nodoc
abstract mixin class $RosterListingDto_NoMatchesCopyWith<$Res> implements $RosterListingDtoCopyWith<$Res> {
  factory $RosterListingDto_NoMatchesCopyWith(RosterListingDto_NoMatches value, $Res Function(RosterListingDto_NoMatches) _then) = _$RosterListingDto_NoMatchesCopyWithImpl;
@useResult
$Res call({
 String? searchedName, List<String>? chosenLocations
});




}
/// @nodoc
class _$RosterListingDto_NoMatchesCopyWithImpl<$Res>
    implements $RosterListingDto_NoMatchesCopyWith<$Res> {
  _$RosterListingDto_NoMatchesCopyWithImpl(this._self, this._then);

  final RosterListingDto_NoMatches _self;
  final $Res Function(RosterListingDto_NoMatches) _then;

/// Create a copy of RosterListingDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? searchedName = freezed,Object? chosenLocations = freezed,}) {
  return _then(RosterListingDto_NoMatches(
searchedName: freezed == searchedName ? _self.searchedName : searchedName // ignore: cast_nullable_to_non_nullable
as String?,chosenLocations: freezed == chosenLocations ? _self._chosenLocations : chosenLocations // ignore: cast_nullable_to_non_nullable
as List<String>?,
  ));
}


}

/// @nodoc


class RosterListingDto_Matches extends RosterListingDto {
  const RosterListingDto_Matches({required  List<StudentItemDto> students}): _students = students,super._();
  

 final  List<StudentItemDto> _students;
 List<StudentItemDto> get students {
  if (_students is EqualUnmodifiableListView) return _students;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_students);
}


/// Create a copy of RosterListingDto
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RosterListingDto_MatchesCopyWith<RosterListingDto_Matches> get copyWith => _$RosterListingDto_MatchesCopyWithImpl<RosterListingDto_Matches>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterListingDto_Matches&&const DeepCollectionEquality().equals(other.students, _students));
}


@override
int get hashCode {
    return Object.hash(runtimeType,const DeepCollectionEquality().hash(_students));
}

@override
String toString() {
    return 'RosterListingDto.matches(students: $students)';
}


}

/// @nodoc
abstract mixin class $RosterListingDto_MatchesCopyWith<$Res> implements $RosterListingDtoCopyWith<$Res> {
  factory $RosterListingDto_MatchesCopyWith(RosterListingDto_Matches value, $Res Function(RosterListingDto_Matches) _then) = _$RosterListingDto_MatchesCopyWithImpl;
@useResult
$Res call({
 List<StudentItemDto> students
});




}
/// @nodoc
class _$RosterListingDto_MatchesCopyWithImpl<$Res>
    implements $RosterListingDto_MatchesCopyWith<$Res> {
  _$RosterListingDto_MatchesCopyWithImpl(this._self, this._then);

  final RosterListingDto_Matches _self;
  final $Res Function(RosterListingDto_Matches) _then;

/// Create a copy of RosterListingDto
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? students = null,}) {
  return _then(RosterListingDto_Matches(
students: null == students ? _self._students : students // ignore: cast_nullable_to_non_nullable
as List<StudentItemDto>,
  ));
}


}

/// @nodoc
mixin _$RosterState {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterState);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RosterState()';
}


}

/// @nodoc
class $RosterStateCopyWith<$Res>  {
$RosterStateCopyWith(RosterState _, $Res Function(RosterState) __);
}


/// Adds pattern-matching-related methods to [RosterState].
extension RosterStatePatterns on RosterState {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RosterState_Idle value)?  idle,TResult Function( RosterState_Loading value)?  loading,TResult Function( RosterState_Loaded value)?  loaded,TResult Function( RosterState_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RosterState_Idle() when idle != null:
return idle(_that);case RosterState_Loading() when loading != null:
return loading(_that);case RosterState_Loaded() when loaded != null:
return loaded(_that);case RosterState_Failure() when failure != null:
return failure(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RosterState_Idle value)  idle,required TResult Function( RosterState_Loading value)  loading,required TResult Function( RosterState_Loaded value)  loaded,required TResult Function( RosterState_Failure value)  failure,}){
final _that = this;
switch (_that) {
case RosterState_Idle():
return idle(_that);case RosterState_Loading():
return loading(_that);case RosterState_Loaded():
return loaded(_that);case RosterState_Failure():
return failure(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RosterState_Idle value)?  idle,TResult? Function( RosterState_Loading value)?  loading,TResult? Function( RosterState_Loaded value)?  loaded,TResult? Function( RosterState_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case RosterState_Idle() when idle != null:
return idle(_that);case RosterState_Loading() when loading != null:
return loading(_that);case RosterState_Loaded() when loaded != null:
return loaded(_that);case RosterState_Failure() when failure != null:
return failure(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  idle,TResult Function()?  loading,TResult Function( RosterListingDto listing,  List<String> availableLocations,  LocationFilterDto locationFilter,  bool canClearSearch,  bool isFiltering)?  loaded,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RosterState_Idle() when idle != null:
return idle();case RosterState_Loading() when loading != null:
return loading();case RosterState_Loaded() when loaded != null:
return loaded(_that.listing,_that.availableLocations,_that.locationFilter,_that.canClearSearch,_that.isFiltering);case RosterState_Failure() when failure != null:
return failure(_that.report);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  idle,required TResult Function()  loading,required TResult Function( RosterListingDto listing,  List<String> availableLocations,  LocationFilterDto locationFilter,  bool canClearSearch,  bool isFiltering)  loaded,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case RosterState_Idle():
return idle();case RosterState_Loading():
return loading();case RosterState_Loaded():
return loaded(_that.listing,_that.availableLocations,_that.locationFilter,_that.canClearSearch,_that.isFiltering);case RosterState_Failure():
return failure(_that.report);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  idle,TResult? Function()?  loading,TResult? Function( RosterListingDto listing,  List<String> availableLocations,  LocationFilterDto locationFilter,  bool canClearSearch,  bool isFiltering)?  loaded,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case RosterState_Idle() when idle != null:
return idle();case RosterState_Loading() when loading != null:
return loading();case RosterState_Loaded() when loaded != null:
return loaded(_that.listing,_that.availableLocations,_that.locationFilter,_that.canClearSearch,_that.isFiltering);case RosterState_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class RosterState_Idle extends RosterState {
  const RosterState_Idle(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterState_Idle);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RosterState.idle()';
}


}




/// @nodoc


class RosterState_Loading extends RosterState {
  const RosterState_Loading(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterState_Loading);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RosterState.loading()';
}


}




/// @nodoc


class RosterState_Loaded extends RosterState {
  const RosterState_Loaded({required this.listing, required  List<String> availableLocations, required this.locationFilter, required this.canClearSearch, required this.isFiltering}): _availableLocations = availableLocations,super._();
  

 final  RosterListingDto listing;
 final  List<String> _availableLocations;
 List<String> get availableLocations {
  if (_availableLocations is EqualUnmodifiableListView) return _availableLocations;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_availableLocations);
}

 final  LocationFilterDto locationFilter;
 final  bool canClearSearch;
 final  bool isFiltering;

/// Create a copy of RosterState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RosterState_LoadedCopyWith<RosterState_Loaded> get copyWith => _$RosterState_LoadedCopyWithImpl<RosterState_Loaded>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterState_Loaded&&(identical(other.listing, listing) || other.listing == listing)&&const DeepCollectionEquality().equals(other.availableLocations, _availableLocations)&&(identical(other.locationFilter, locationFilter) || other.locationFilter == locationFilter)&&(identical(other.canClearSearch, canClearSearch) || other.canClearSearch == canClearSearch)&&(identical(other.isFiltering, isFiltering) || other.isFiltering == isFiltering));
}


@override
int get hashCode {
    return Object.hash(runtimeType,listing,const DeepCollectionEquality().hash(_availableLocations),locationFilter,canClearSearch,isFiltering);
}

@override
String toString() {
    return 'RosterState.loaded(listing: $listing, availableLocations: $availableLocations, locationFilter: $locationFilter, canClearSearch: $canClearSearch, isFiltering: $isFiltering)';
}


}

/// @nodoc
abstract mixin class $RosterState_LoadedCopyWith<$Res> implements $RosterStateCopyWith<$Res> {
  factory $RosterState_LoadedCopyWith(RosterState_Loaded value, $Res Function(RosterState_Loaded) _then) = _$RosterState_LoadedCopyWithImpl;
@useResult
$Res call({
 RosterListingDto listing, List<String> availableLocations, LocationFilterDto locationFilter, bool canClearSearch, bool isFiltering
});


$RosterListingDtoCopyWith<$Res> get listing;$LocationFilterDtoCopyWith<$Res> get locationFilter;

}
/// @nodoc
class _$RosterState_LoadedCopyWithImpl<$Res>
    implements $RosterState_LoadedCopyWith<$Res> {
  _$RosterState_LoadedCopyWithImpl(this._self, this._then);

  final RosterState_Loaded _self;
  final $Res Function(RosterState_Loaded) _then;

/// Create a copy of RosterState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? listing = null,Object? availableLocations = null,Object? locationFilter = null,Object? canClearSearch = null,Object? isFiltering = null,}) {
  return _then(RosterState_Loaded(
listing: null == listing ? _self.listing : listing // ignore: cast_nullable_to_non_nullable
as RosterListingDto,availableLocations: null == availableLocations ? _self._availableLocations : availableLocations // ignore: cast_nullable_to_non_nullable
as List<String>,locationFilter: null == locationFilter ? _self.locationFilter : locationFilter // ignore: cast_nullable_to_non_nullable
as LocationFilterDto,canClearSearch: null == canClearSearch ? _self.canClearSearch : canClearSearch // ignore: cast_nullable_to_non_nullable
as bool,isFiltering: null == isFiltering ? _self.isFiltering : isFiltering // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}

/// Create a copy of RosterState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$RosterListingDtoCopyWith<$Res> get listing {
  
  return $RosterListingDtoCopyWith<$Res>(_self.listing, (value) {
    return _then(_self.copyWith(listing: value));
  });
}/// Create a copy of RosterState
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$LocationFilterDtoCopyWith<$Res> get locationFilter {
  
  return $LocationFilterDtoCopyWith<$Res>(_self.locationFilter, (value) {
    return _then(_self.copyWith(locationFilter: value));
  });
}
}

/// @nodoc


class RosterState_Failure extends RosterState {
  const RosterState_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of RosterState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RosterState_FailureCopyWith<RosterState_Failure> get copyWith => _$RosterState_FailureCopyWithImpl<RosterState_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RosterState_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'RosterState.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $RosterState_FailureCopyWith<$Res> implements $RosterStateCopyWith<$Res> {
  factory $RosterState_FailureCopyWith(RosterState_Failure value, $Res Function(RosterState_Failure) _then) = _$RosterState_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$RosterState_FailureCopyWithImpl<$Res>
    implements $RosterState_FailureCopyWith<$Res> {
  _$RosterState_FailureCopyWithImpl(this._self, this._then);

  final RosterState_Failure _self;
  final $Res Function(RosterState_Failure) _then;

/// Create a copy of RosterState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(RosterState_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
